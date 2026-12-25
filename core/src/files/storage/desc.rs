use std::{io::SeekFrom, path::PathBuf, process::Stdio};

use tokio::{fs::File, io::AsyncSeekExt};

use crate::files::storage::{FileStorageError, StageWriter, StorageReader, stage::StagedFile};

pub struct StageDescriptor {
    stage: StagedFile,
    desc: File,
}

impl StageDescriptor {
    pub(super) fn new(temp_path: PathBuf, commit_path: PathBuf, desc: File) -> Self {
        StageDescriptor {
            stage: StagedFile::new(temp_path, commit_path),
            desc,
        }
    }

    #[inline]
    pub async fn try_stdio(&self) -> std::io::Result<Stdio> {
        file_to_stdio(&self.desc).await
    }

    #[inline]
    pub fn into_writer(self, buf_cap: usize) -> StageWriter {
        StageWriter::new(self.stage, self.desc, buf_cap)
    }

    pub async fn commit(self) -> Result<u64, FileStorageError> {
        let meta = self.desc.metadata().await?;

        self.stage.commit().await?;

        Ok(meta.len())
    }

    pub async fn abort(self) -> Result<(), FileStorageError> {
        self.stage.abort().await?;
        Ok(())
    }
}

pub struct ReadDescriptor {
    desc: File,
    size_bytes: u64,
}

impl ReadDescriptor {
    pub(super) fn new(desc: File, size_bytes: u64) -> Self {
        ReadDescriptor { desc, size_bytes }
    }

    #[inline]
    pub async fn try_stdio(&self) -> std::io::Result<Stdio> {
        file_to_stdio(&self.desc).await
    }

    pub fn into_reader(self, buf_cap: usize) -> StorageReader {
        StorageReader::new(self.desc, buf_cap, self.size_bytes)
    }

    pub(super) async fn into_reader_range(
        self,
        buf_cap: usize,
        start: u64,
        end: Option<u64>,
    ) -> Result<StorageReader, FileStorageError> {
        if start > self.size_bytes() {
            return Err(FileStorageError::InvalidSeek);
        }

        if let Some(end) = end
            && (end < start || end >= self.size_bytes())
        {
            return Err(FileStorageError::InvalidSeek);
        }

        let mut reader = self.into_reader(buf_cap);
        reader.seek(SeekFrom::Start(start)).await?;

        match end {
            Some(end) => {
                let to_read = end.saturating_sub(start) + 1;
                reader.set_len(to_read);
            }
            None => reader.set_len(reader.size_bytes() - start),
        };

        Ok(reader)
    }

    pub fn size_bytes(&self) -> u64 {
        self.size_bytes
    }
}

async fn file_to_stdio(file: &File) -> std::io::Result<Stdio> {
    let file_std = file.try_clone().await?.into_std().await;
    Ok(Stdio::from(file_std))
}
