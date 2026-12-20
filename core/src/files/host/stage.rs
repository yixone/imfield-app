use std::{path::PathBuf, process::Stdio};

use futures::TryStreamExt;
use tokio::{
    fs::File,
    io::{AsyncRead, AsyncWriteExt, BufWriter},
};
use tokio_util::io::ReaderStream;

use crate::{
    common::utils::{fs::create_parents, futures::asyncify},
    files::host::FileHostError,
};

/// A file staged for atomic publication
///
/// A staged file is written to a temporary path and can be published
/// at its target path using [`StorageStage::commit`]. Dropping an uncommitted
/// staged file removes its temporary file
pub struct StorageStage {
    desc: File,
    cleanup: bool,
    temp_path: PathBuf,
    commit_path: PathBuf,
}

// NOTE: In the current implementation, there may be race conditions related to writing to a file.
// This issue needs to be addressed in the future.
impl StorageStage {
    /// Creates a new [`StorageStage`]
    pub fn new(desc: File, temp: PathBuf, commit: PathBuf) -> Self {
        StorageStage {
            desc,
            cleanup: true,
            temp_path: temp,
            commit_path: commit,
        }
    }

    /// Tries to convert the staged file into [`Stdio`]
    ///
    /// This allows the file to be used as an input or output stream of an external process
    pub async fn try_stdio(&self) -> std::io::Result<Stdio> {
        let file_std = self.desc.try_clone().await?.into_std().await;
        Ok(Stdio::from(file_std))
    }

    /// Writers data from the asynchronous readet into the staged file
    ///
    /// The reader is consumed until EOF
    pub async fn write_reader<R>(&mut self, reader: R) -> Result<(), FileHostError>
    where
        R: AsyncRead + Unpin,
    {
        self.write_reader_callback(reader, |_| Ok(())).await
    }

    /// Writers data from the asynchronous readet into the staged file
    ///
    /// The callback is called for each chunk from the reader, before
    /// the chunk is written to the staged file
    pub async fn write_reader_callback<R, F>(
        &mut self,
        reader: R,
        mut callback: F,
    ) -> std::result::Result<(), FileHostError>
    where
        R: AsyncRead + Unpin,
        F: FnMut(&[u8]) -> Result<(), FileHostError>,
    {
        let mut writer = self.writer();
        let mut reader = ReaderStream::with_capacity(reader, 32 * 1024);

        while let Some(chunk) = reader.try_next().await.map_err(FileHostError::from)? {
            callback(&chunk)?;
            writer.write_all(&chunk).await?;
        }
        writer.flush().await?;

        Ok(())
    }

    /// Atomically publishes the staged file at its target path
    pub async fn commit(mut self) -> Result<u64, FileHostError> {
        self.desc.flush().await?;

        let meta = self.desc.metadata().await?;
        let size_bytes = meta.len();

        let (from, to) = (self.temp_path.clone(), self.commit_path.clone());
        create_parents(&to).await?;

        asyncify(move || imfield_fs_utils::rename_exclusive(from, to)).await??;
        self.cleanup = false;

        Ok(size_bytes)
    }

    /// Aborts the staged file and removes its temporary file
    pub async fn abort(mut self) -> Result<(), FileHostError> {
        self.cleanup = false;
        match tokio::fs::remove_file(&self.temp_path).await {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    fn writer(&mut self) -> BufWriter<&mut File> {
        BufWriter::new(&mut self.desc)
    }
}

impl Drop for StorageStage {
    fn drop(&mut self) {
        if !self.cleanup {
            return;
        }
        let _ = std::fs::remove_file(&self.temp_path);
    }
}
