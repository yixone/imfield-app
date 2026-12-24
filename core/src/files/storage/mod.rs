#![allow(async_fn_in_trait)]

use std::{io::SeekFrom, path::PathBuf};

use tokio::{
    fs::{File, OpenOptions},
    io::{AsyncSeekExt, BufReader},
};

use crate::common::utils::{
    fs::{create_parents, remove_parents},
    futures::asyncify,
};

mod stage;

pub use stage::StageGuard;

mod error;
mod io;
mod path;

pub use error::FileStorageError;
pub use io::{ReadDescriptor, StorageReader, StorageWriter, WriteDescriptor};
pub use path::FileStoragePath;

#[derive(Debug)]
pub struct FileStorage {
    root: PathBuf,
    buf_size: usize,
}

impl FileStorage {
    /// Creates a new [`FileStorage`]
    pub fn new(root: impl Into<PathBuf>, buf_size: usize) -> Result<Self, FileStorageError> {
        let root = root.into();
        std::fs::create_dir_all(&root)?;

        Ok(FileStorage { root, buf_size })
    }

    /// Resolves a logical storage path to its physical filesystem path
    pub fn realpath(&self, path: impl AsRef<FileStoragePath>) -> PathBuf {
        self.root.join(path.as_ref().as_str())
    }

    async fn _create(
        &self,
        path: impl AsRef<FileStoragePath>,
    ) -> Result<(File, PathBuf, PathBuf), FileStorageError> {
        let path = path.as_ref();

        let dest_path = self.realpath(path);
        if tokio::fs::try_exists(&dest_path).await? {
            return Err(FileStorageError::AlreadyExists);
        }

        let temp_path = self.realpath(FileStoragePath::new_temp());

        create_parents(&temp_path).await?;

        let file = File::create_new(&temp_path).await?;

        Ok((file, temp_path, dest_path))
    }

    pub async fn create_descriptor(
        &self,
        path: impl AsRef<FileStoragePath>,
    ) -> Result<StageGuard<WriteDescriptor>, FileStorageError> {
        let (file, temp_path, dest_path) = self._create(path).await?;
        let desc = WriteDescriptor::new(file);

        Ok(StageGuard::new(desc, temp_path, dest_path))
    }

    pub async fn create_writer(
        &self,
        path: impl AsRef<FileStoragePath>,
    ) -> Result<StageGuard<StorageWriter>, FileStorageError> {
        let (file, temp_path, dest_path) = self._create(path).await?;
        let writer = StorageWriter::new(file, 32 * 1024);

        Ok(StageGuard::new(writer, temp_path, dest_path))
    }

    pub async fn get_read_descriptor(
        &self,
        path: impl AsRef<FileStoragePath>,
    ) -> Result<ReadDescriptor, FileStorageError> {
        let path = self.realpath(path);
        let file = OpenOptions::new()
            .read(true)
            .write(false)
            .open(path)
            .await?;
        let desc = ReadDescriptor::new(file);
        Ok(desc)
    }

    /// Opens a stored file for reading
    ///
    /// The reader starts at the beginning of the file and reads until EOF
    pub async fn get_reader(
        &self,
        path: impl AsRef<FileStoragePath>,
    ) -> Result<StorageReader, FileStorageError> {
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
        path: impl AsRef<FileStoragePath>,
        start: u64,
        end: Option<u64>,
    ) -> Result<StorageReader, FileStorageError> {
        let path = self.realpath(path);
        let meta = tokio::fs::metadata(&path).await?;

        if start > meta.len() {
            return Err(FileStorageError::InvalidSeek);
        }

        if let Some(end) = end
            && (end < start || end >= meta.len())
        {
            return Err(FileStorageError::InvalidSeek);
        }

        let mut file = File::open(&path).await?;
        file.seek(SeekFrom::Start(start)).await?;

        let reader = BufReader::with_capacity(self.buf_size, file);

        Ok(match end {
            Some(end) => {
                let to_read = end.saturating_sub(start) + 1;
                StorageReader::new(reader, to_read)
            }
            None => StorageReader::new(reader, meta.len() - start),
        })
    }

    /// Returns disk usage statistics for the storage filesystem
    pub async fn disk_usage(&self) -> Result<imfield_fs_utils::FileSystemSpace, FileStorageError> {
        let path = self.root.to_path_buf();
        let stats = asyncify(move || imfield_fs_utils::storage_stats(path)).await??;
        Ok(stats)
    }

    /// Returns a [`FileStorageError::NoSpace`] error if there is insufficient space in the storage
    #[inline]
    pub async fn ensure_enough_space(&self, required: u64) -> Result<(), FileStorageError> {
        if self.disk_usage().await?.bytes_free() < required {
            return Err(FileStorageError::NoSpace);
        }
        Ok(())
    }

    /// Returns whether a file exists at the specified storage path
    pub async fn exists(
        &self,
        path: impl AsRef<FileStoragePath>,
    ) -> Result<bool, FileStorageError> {
        let path = self.realpath(path);
        let exists = tokio::fs::try_exists(path).await?;
        Ok(exists)
    }

    /// Renames a stored file to another storage path
    pub async fn rename(
        &self,
        from: impl AsRef<FileStoragePath>,
        to: impl AsRef<FileStoragePath>,
    ) -> Result<(), FileStorageError> {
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
        from: impl AsRef<FileStoragePath>,
        to: impl AsRef<FileStoragePath>,
    ) -> Result<(), FileStorageError> {
        let from = self.realpath(from);
        let to = self.realpath(to);

        create_parents(&to).await?;

        let from_cloned = from.clone();
        asyncify(move || imfield_fs_utils::rename_exclusive(from_cloned, to)).await??;
        remove_parents(&self.root, &from).await?;
        Ok(())
    }

    /// Removes a stored file
    pub async fn remove(
        &self,
        path: impl AsRef<FileStoragePath>,
    ) -> Result<bool, FileStorageError> {
        let path = self.realpath(path);

        match tokio::fs::remove_file(&path).await {
            Ok(_) => {
                remove_parents(&self.root, &path).await?;
                Ok(true)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(FileStorageError::Io(e)),
        }
    }
}
