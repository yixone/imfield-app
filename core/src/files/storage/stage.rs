use std::path::PathBuf;

use crate::{
    common::utils::{fs::create_parents, futures::asyncify},
    files::storage::FileStorageError,
};

/// A file staged for atomic publication
///
/// A staged file is written to a temporary path and can be published
/// at its target path using [`StagedFile::commit`]. Dropping an uncommitted
/// staged file removes its temporary file
pub struct StagedFile {
    cleanup: bool,
    temp_path: PathBuf,
    commit_path: PathBuf,
}

impl StagedFile {
    /// Creates a new [`StagedFile`]
    pub(super) fn new(temp: PathBuf, commit: PathBuf) -> Self {
        StagedFile {
            cleanup: true,
            temp_path: temp,
            commit_path: commit,
        }
    }

    /// Atomically publishes the staged file at its target path
    pub async fn commit(mut self) -> Result<(), FileStorageError> {
        let (from, to) = (self.temp_path.clone(), self.commit_path.clone());
        create_parents(&to).await?;

        asyncify(move || imfield_fs_utils::rename_exclusive(from, to)).await??;
        self.cleanup = false;

        Ok(())
    }

    /// Aborts the staged file and removes its temporary file
    pub async fn abort(mut self) -> Result<(), FileStorageError> {
        self.cleanup = false;
        match tokio::fs::remove_file(&self.temp_path).await {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}

impl Drop for StagedFile {
    fn drop(&mut self) {
        if !self.cleanup {
            return;
        }
        let _ = std::fs::remove_file(&self.temp_path);
    }
}
