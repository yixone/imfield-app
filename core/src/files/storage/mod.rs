use std::path::PathBuf;

use tokio::fs::{File, OpenOptions};

use crate::common::utils::{
    fs::{create_parents, remove_parents},
    futures::asyncify,
};

mod desc;
mod io;
mod stage;

mod error;
mod path;

pub use error::FileStorageError;
pub use path::FileStoragePath;

pub use desc::{ReadDescriptor, StageDescriptor};
pub use io::{StageWriter, StorageReader};

#[derive(Debug)]
pub struct FileStorage {
    root: PathBuf,
}

impl FileStorage {
    /// Creates a new [`FileStorage`]
    pub fn new(root: impl Into<PathBuf>) -> Result<Self, FileStorageError> {
        let root = root.into();
        std::fs::create_dir_all(&root)?;

        Ok(FileStorage { root })
    }

    /// Resolves a logical storage path to its physical filesystem path
    pub fn realpath(&self, path: impl AsRef<FileStoragePath>) -> PathBuf {
        self.root.join(path.as_ref().as_str())
    }

    pub async fn create(
        &self,
        path: impl AsRef<FileStoragePath>,
    ) -> Result<StageDescriptor, FileStorageError> {
        let path = path.as_ref();

        let dest_path = self.realpath(path);
        if tokio::fs::try_exists(&dest_path).await? {
            return Err(FileStorageError::AlreadyExists);
        }

        let temp_path = self.realpath(FileStoragePath::new_temp());

        create_parents(&temp_path).await?;

        let file = File::create_new(&temp_path).await?;

        Ok(StageDescriptor::new(temp_path, dest_path, file))
    }

    #[inline]
    pub async fn create_writer(
        &self,
        path: impl AsRef<FileStoragePath>,
    ) -> Result<StageWriter, FileStorageError> {
        Ok(self.create(path).await?.into_writer(32 * 1024))
    }

    pub async fn get(
        &self,
        path: impl AsRef<FileStoragePath>,
    ) -> Result<ReadDescriptor, FileStorageError> {
        let path = self.realpath(path);
        let file = OpenOptions::new()
            .read(true)
            .write(false)
            .open(path)
            .await?;
        let meta = file.metadata().await?;
        let size_bytes = meta.len();

        Ok(ReadDescriptor::new(file, size_bytes))
    }

    /// Opens a stored file for reading
    ///
    /// The reader starts at the beginning of the file and reads until EOF
    pub async fn get_reader(
        &self,
        path: impl AsRef<FileStoragePath>,
    ) -> Result<StorageReader, FileStorageError> {
        self.get_reader_range(path, 0, None).await
    }

    /// Opens a stored file for reading from a specified byte range
    ///
    /// `start` specifies the first byte to read and `end`, when specified,
    /// specifies the last byte to read inclusively
    ///
    /// For example, `start = 10` and `end = Some(19)` reads bytes `10..=19`
    ///
    /// The requested range must be within the file bounds
    pub async fn get_reader_range(
        &self,
        path: impl AsRef<FileStoragePath>,
        start: u64,
        end: Option<u64>,
    ) -> Result<StorageReader, FileStorageError> {
        let file = self.get(path).await?;
        file.into_reader_range(32 * 1024, start, end).await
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
