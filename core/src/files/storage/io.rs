use std::{pin::pin, process::Stdio};

use futures::TryStreamExt;
use tokio::{
    fs::File,
    io::{AsyncRead, AsyncSeek, AsyncWriteExt, BufReader, BufWriter},
};
use tokio_util::io::ReaderStream;

use crate::files::storage::{FileStorageError, stage::StagedEntity};

pub struct WriteDescriptor {
    desc: File,
}

pub struct ReadDescriptor {
    desc: File,
}

impl WriteDescriptor {
    pub(super) fn new(desc: File) -> Self {
        WriteDescriptor { desc }
    }

    pub async fn try_stdio(&self) -> std::io::Result<Stdio> {
        let file_std = self.desc.try_clone().await?.into_std().await;
        Ok(Stdio::from(file_std))
    }
}

impl ReadDescriptor {
    pub(super) fn new(desc: File) -> Self {
        ReadDescriptor { desc }
    }

    pub async fn try_stdio(&self) -> std::io::Result<Stdio> {
        let file_std = self.desc.try_clone().await?.into_std().await;
        Ok(Stdio::from(file_std))
    }
}

impl StagedEntity for WriteDescriptor {
    async fn on_commit(&mut self) -> Result<u64, FileStorageError> {
        let meta = self.desc.metadata().await?;
        let size_bytes = meta.len();

        Ok(size_bytes)
    }

    async fn on_abort(&mut self) -> Result<(), FileStorageError> {
        Ok(())
    }
}

pub struct StorageWriter {
    writer: BufWriter<File>,
    bytes_written: u64,
}

impl StorageWriter {
    pub(super) fn new(file: File, writer_cap: usize) -> Self {
        Self {
            writer: BufWriter::with_capacity(writer_cap, file),
            bytes_written: 0,
        }
    }

    pub async fn flush(&mut self) -> Result<(), FileStorageError> {
        self.writer.flush().await?;

        Ok(())
    }

    pub async fn write(&mut self, data: impl AsRef<[u8]>) -> Result<(), FileStorageError> {
        let bytes = data.as_ref();

        self.writer.write_all(bytes).await?;
        self.bytes_written += bytes.len() as u64;

        Ok(())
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

impl StagedEntity for StorageWriter {
    async fn on_commit(&mut self) -> Result<u64, FileStorageError> {
        self.flush().await?;
        Ok(self.bytes_written)
    }

    async fn on_abort(&mut self) -> Result<(), FileStorageError> {
        self.writer.shutdown().await?;
        Ok(())
    }
}

pub struct StorageReader {
    reader: BufReader<File>,
    len: u64,
}

impl StorageReader {
    pub(super) fn new(reader: BufReader<File>, len: u64) -> Self {
        StorageReader { reader, len }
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
