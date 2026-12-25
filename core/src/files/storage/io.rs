use std::pin::pin;

use futures::TryStreamExt;
use tokio::{
    fs::File,
    io::{AsyncRead, AsyncSeek, AsyncWriteExt, BufReader, BufWriter},
};
use tokio_util::io::ReaderStream;

use crate::files::storage::{FileStorageError, stage::StagedFile};

pub struct StageWriter {
    stage: StagedFile,
    writer: BufWriter<File>,
    bytes_written: u64,
}

impl StageWriter {
    pub(super) fn new(stage: StagedFile, file: File, buf_cap: usize) -> Self {
        StageWriter {
            stage,
            writer: BufWriter::with_capacity(buf_cap, file),
            bytes_written: 0,
        }
    }

    pub async fn commit(mut self) -> Result<u64, FileStorageError> {
        self.writer.flush().await?;
        self.stage.commit().await?;
        Ok(self.bytes_written)
    }

    pub async fn abort(mut self) -> Result<(), FileStorageError> {
        self.writer.shutdown().await?;
        self.stage.abort().await?;
        Ok(())
    }

    pub async fn write(&mut self, data: impl AsRef<[u8]>) -> Result<(), FileStorageError> {
        let bytes = data.as_ref();

        self.writer.write_all(bytes).await?;
        self.bytes_written += bytes.len() as u64;

        Ok(())
    }

    pub async fn write_reader<R>(&mut self, reader: R) -> Result<(), FileStorageError>
    where
        R: AsyncRead + Unpin,
    {
        self.write_reader_callback(reader, |_| Ok(())).await
    }

    pub async fn write_reader_callback<R, F>(
        &mut self,
        reader: R,
        mut callback: F,
    ) -> std::result::Result<(), FileStorageError>
    where
        R: AsyncRead + Unpin,
        F: FnMut(&[u8]) -> Result<(), FileStorageError>,
    {
        let mut reader = ReaderStream::with_capacity(reader, 32 * 1024);
        while let Some(chunk) = reader.try_next().await.map_err(FileStorageError::from)? {
            callback(&chunk)?;
            self.write(chunk).await?;
        }

        Ok(())
    }
}

pub struct StorageReader {
    reader: BufReader<File>,
    len: u64,
}

impl StorageReader {
    pub(super) fn new(file: File, buf_cap: usize, len: u64) -> Self {
        StorageReader {
            reader: BufReader::with_capacity(buf_cap, file),
            len,
        }
    }

    pub(super) fn set_len(&mut self, len: u64) {
        self.len = len;
    }

    pub fn size_bytes(&self) -> u64 {
        self.len
    }
}

impl AsyncRead for StorageReader {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        pin!(&mut self.reader).poll_read(cx, buf)
    }
}

impl AsyncSeek for StorageReader {
    fn poll_complete(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<u64>> {
        pin!(&mut self.reader).poll_complete(cx)
    }

    fn start_seek(
        mut self: std::pin::Pin<&mut Self>,
        position: std::io::SeekFrom,
    ) -> std::io::Result<()> {
        pin!(&mut self.reader).start_seek(position)
    }
}
