use std::{
    path::{Path, PathBuf},
    process::Stdio,
};

use tokio::fs::{File, OpenOptions};

/// An opened file entry in the local storage
///
/// Holds an open file and its internal storage path
///
/// A `StorageFsEntry` can be opened with read-only or read-write access.
/// It can also be converted into [`Stdio`] to pass the file handle to an
/// external process without exposing the underlying filesystem path
#[derive(Debug)]
pub struct StorageFsEntry {
    desc: File,
    path: PathBuf,
}

impl StorageFsEntry {
    fn new(file: File, path: impl Into<PathBuf>) -> Self {
        StorageFsEntry {
            desc: file,
            path: path.into(),
        }
    }

    /// Creates a new file, truncating it if it already exists
    pub(super) async fn create(path: impl AsRef<Path>) -> std::io::Result<Self> {
        let path = path.as_ref();
        let file = File::create(&path).await?;
        Ok(StorageFsEntry::new(file, path))
    }

    /// Creates a new file, failing if a file already exists at the given path
    pub(super) async fn create_new(path: impl AsRef<Path>) -> std::io::Result<Self> {
        let path = path.as_ref();
        let file = File::create_new(&path).await?;
        Ok(StorageFsEntry::new(file, path))
    }

    /// Opens an existing file with read-write access
    pub(super) async fn open(path: impl AsRef<Path>) -> std::io::Result<Self> {
        let path = path.as_ref();
        let file = OpenOptions::new()
            .write(true)
            .read(true)
            .open(&path)
            .await?;
        Ok(StorageFsEntry::new(file, path))
    }

    /// Opens an existing file with read-only access
    pub(super) async fn open_readonly(path: impl AsRef<Path>) -> std::io::Result<Self> {
        let path = path.as_ref();
        let file = OpenOptions::new()
            .write(false)
            .read(true)
            .open(&path)
            .await?;
        Ok(StorageFsEntry::new(file, path))
    }

    /// Converts the file handle into [`Stdio`], transferring ownership
    /// of the handle
    ///
    /// This allows the file to be used as an input or output stream of an external process
    pub async fn into_stdio(self) -> Stdio {
        let std = self.desc.into_std().await;
        Stdio::from(std)
    }
}
