use std::{io::SeekFrom, path::PathBuf};

use crate::{
    common::utils::{
        fs::{create_parents, remove_parents},
        futures::asyncify,
    },
    fs::{
        FileHostError, FileHostPath,
        io::{FileReader, FileWriter, ForeignUploader, LocalFile, StagedFile},
        path::FileHostLayout,
    },
};

use tokio::{
    fs::File,
    io::{AsyncSeekExt, BufReader, BufWriter},
};

#[derive(Debug)]
pub struct FileHost {
    root: PathBuf,
    buf_size: usize,
}

impl FileHost {
    /// Creates a new [`FileHost`]
    pub fn new(root: impl Into<PathBuf>, buf_size: usize) -> Result<Self, FileHostError> {
        let root = root.into();
        std::fs::create_dir_all(&root)?;

        Ok(FileHost { root, buf_size })
    }

    /// Resolves a logical storage path to its physical filesystem path
    pub fn realpath(&self, path: impl AsRef<FileHostPath>) -> PathBuf {
        self.root.join(path.as_ref().as_str())
    }

    /// Creates a writer for a new staged file
    ///
    /// The target path must not already exist
    pub async fn create_writer(
        &self,
        path: impl AsRef<FileHostPath>,
    ) -> Result<FileWriter, FileHostError> {
        let staged = self.stage(path).await?;

        let file = File::create_new(&staged.temp_path).await?;
        let writer = BufWriter::with_capacity(self.buf_size, file);

        Ok(FileWriter::new(staged, writer))
    }

    /// Creates a foreign uploader for a new staged file
    ///
    /// The returned [`ForeignUploader`] provides a temporary filesystem path
    /// where an external process or another writer can create the file
    ///
    /// The target path must not already exists
    pub async fn create_uploader(
        &self,
        path: impl AsRef<FileHostPath>,
    ) -> Result<ForeignUploader, FileHostError> {
        let staged = self.stage(path).await?;

        Ok(ForeignUploader::new(staged))
    }

    /// Creates a staged file for the specified storage path
    ///
    /// The target path must not already exists
    async fn stage(&self, path: impl AsRef<FileHostPath>) -> Result<StagedFile, FileHostError> {
        let path = path.as_ref();

        let dest_path = self.realpath(path);
        if tokio::fs::try_exists(&dest_path).await? {
            return Err(FileHostError::AlreadyExists);
        }

        let temp_path = {
            let path = FileHostLayout::temp_path(path.clone())?;
            self.realpath(path)
        };

        create_parents(&temp_path).await?;

        Ok(StagedFile::new(temp_path, dest_path, path.clone(), true))
    }

    /// Opens a locally stored file
    ///
    /// Returns a [`LocalFile`] containing the physical filesystem path of the
    /// stored file
    pub async fn get_local(
        &self,
        path: impl AsRef<FileHostPath>,
    ) -> Result<LocalFile, FileHostError> {
        let path = self.realpath(path);
        let meta = tokio::fs::metadata(&path).await?;

        Ok(LocalFile::new(path, meta.len()))
    }

    /// Opens a stored file for reading
    ///
    /// The reader starts at the beginning of the file and reads until EOF
    pub async fn get_reader(
        &self,
        path: impl AsRef<FileHostPath>,
    ) -> Result<FileReader, FileHostError> {
        self.get_reader_seek(path, 0, None).await
    }

    /// Opens a stored file for reading from a specified byte range
    ///
    /// `start` specifies the first byte to read and `end`, when specified,
    /// specifies the last byte to read inclusively
    ///
    /// For example, `start = 10` and `end = Some(19)` reads bytes `10..=19`
    ///
    /// The requested range must be within the file bounds
    pub async fn get_reader_seek(
        &self,
        path: impl AsRef<FileHostPath>,
        start: u64,
        end: Option<u64>,
    ) -> Result<FileReader, FileHostError> {
        let path = self.realpath(path);
        let meta = tokio::fs::metadata(&path).await?;

        if start > meta.len() {
            return Err(FileHostError::InvalidSeek);
        }

        if let Some(end) = end
            && (end < start || end >= meta.len())
        {
            return Err(FileHostError::InvalidSeek);
        }

        let mut file = File::open(&path).await?;
        file.seek(SeekFrom::Start(start)).await?;

        let reader = BufReader::with_capacity(self.buf_size, file);

        Ok(match end {
            Some(end) => {
                let to_read = end.saturating_sub(start) + 1;
                FileReader::new(reader, to_read)
            }
            None => FileReader::new(reader, meta.len() - start),
        })
    }

    /// Returns disk usage statistics for the storage filesystem
    pub async fn disk_usage(&self) -> Result<imfield_fs_utils::FileSystemSpace, FileHostError> {
        let path = self.root.to_path_buf();
        let stats = asyncify(move || imfield_fs_utils::storage_stats(path)).await??;
        Ok(stats)
    }

    /// Returns a [`FileStorageError::NoSpace`] error if there is insufficient space in the storage
    #[inline]
    pub async fn ensure_enough_space(&self, required: u64) -> Result<(), FileHostError> {
        if self.disk_usage().await?.bytes_free() < required {
            return Err(FileHostError::NoSpace);
        }
        Ok(())
    }

    /// Returns whether a file exists at the specified storage path
    pub async fn exists(&self, path: impl AsRef<FileHostPath>) -> Result<bool, FileHostError> {
        let path = self.realpath(path);
        let exists = tokio::fs::try_exists(path).await?;
        Ok(exists)
    }

    /// Renames a stored file to another storage path
    pub async fn rename(
        &self,
        from: impl AsRef<FileHostPath>,
        to: impl AsRef<FileHostPath>,
    ) -> Result<(), FileHostError> {
        let from = self.realpath(from);
        let to = self.realpath(to);

        create_parents(&to).await?;

        tokio::fs::rename(&from, to).await?;
        remove_parents(&self.root, &from).await?;
        Ok(())
    }

    /// Exclusively renames a stored file to another storage path
    pub async fn rename_exclusive(
        &self,
        from: impl AsRef<FileHostPath>,
        to: impl AsRef<FileHostPath>,
    ) -> Result<(), FileHostError> {
        let from = self.realpath(from);
        let to = self.realpath(to);

        create_parents(&to).await?;

        let from_cloned = from.clone();
        asyncify(move || imfield_fs_utils::rename_exclusive(from_cloned, to)).await??;
        remove_parents(&self.root, &from).await?;
        Ok(())
    }

    /// Removes a stored file
    pub async fn remove(&self, path: impl AsRef<FileHostPath>) -> Result<bool, FileHostError> {
        let path = self.realpath(path);

        match tokio::fs::remove_file(&path).await {
            Ok(_) => {
                remove_parents(&self.root, &path).await?;
                Ok(true)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(FileHostError::Io(e)),
        }
    }
}
