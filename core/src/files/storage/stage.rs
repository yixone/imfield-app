use std::{path::PathBuf, process::Stdio};

use tokio::io::AsyncRead;

use crate::{
    common::utils::{fs::create_parents, futures::asyncify},
    files::storage::{FileStorageError, WriteDescriptor, StorageWriter},
};

/// A file staged for atomic publication
///
/// A staged file is written to a temporary path and can be published
/// at its target path using [`StageGuard::commit`]. Dropping an uncommitted
/// staged file removes its temporary file
pub struct StageGuard<T: StagedEntity> {
    ent: T,
    cleanup: bool,
    temp_path: PathBuf,
    commit_path: PathBuf,
}

impl<T: StagedEntity> StageGuard<T> {
    pub(super) fn new(ent: T, temp: PathBuf, commit: PathBuf) -> Self {
        StageGuard {
            ent,
            cleanup: true,
            temp_path: temp,
            commit_path: commit,
        }
    }

    /// Atomically publishes the staged file at its target path
    pub async fn commit(mut self) -> Result<u64, FileStorageError> {
        let size_bytes = self.ent.on_commit().await?;

        let (from, to) = (self.temp_path.clone(), self.commit_path.clone());
        create_parents(&to).await?;

        asyncify(move || imfield_fs_utils::rename_exclusive(from, to)).await??;
        self.cleanup = false;

        Ok(size_bytes)
    }

    /// Aborts the staged file and removes its temporary file
    pub async fn abort(mut self) -> Result<(), FileStorageError> {
        self.ent.on_abort().await?;

        self.cleanup = false;
        match tokio::fs::remove_file(&self.temp_path).await {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}

impl StageGuard<WriteDescriptor> {
    #[inline]
    pub async fn try_stdio(&self) -> Result<Stdio, FileStorageError> {
        Ok(self.ent.try_stdio().await?)
    }
}

impl StageGuard<StorageWriter> {
    #[inline]
    pub async fn write(&mut self, data: impl AsRef<[u8]>) -> Result<(), FileStorageError> {
        self.ent.write(data).await
    }

    #[inline]
    pub async fn write_reader<R>(&mut self, reader: R) -> Result<(), FileStorageError>
    where
        R: AsyncRead + Unpin,
    {
        self.write_reader_callback(reader, |_| Ok(())).await
    }

    #[inline]
    pub async fn write_reader_callback<R, F>(
        &mut self,
        reader: R,
        callback: F,
    ) -> std::result::Result<(), FileStorageError>
    where
        R: AsyncRead + Unpin,
        F: FnMut(&[u8]) -> Result<(), FileStorageError>,
    {
        self.ent.write_reader_callback(reader, callback).await
    }
}

impl<T: StagedEntity> Drop for StageGuard<T> {
    fn drop(&mut self) {
        if !self.cleanup {
            return;
        }
        let _ = std::fs::remove_file(&self.temp_path);
    }
}

pub trait StagedEntity: Send + Sync {
    async fn on_commit(&mut self) -> Result<u64, FileStorageError>;

    async fn on_abort(&mut self) -> Result<(), FileStorageError>;
}
