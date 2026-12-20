use std::{
    path::{Path, PathBuf},
    pin::pin,
};

use tokio::{
    fs::File,
    io::{AsyncRead, AsyncSeek, BufReader},
};

/// Provides access to a locally stored file
pub struct LocalFile {
    path: PathBuf,
    len: u64,
}

impl LocalFile {
    /// Creates a new [`LocalFile`]
    pub fn new(path: PathBuf, len: u64) -> Self {
        Self { path, len }
    }

    /// Returns the local filesystem path of this file
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the length of the file
    pub fn len(&self) -> u64 {
        self.len
    }

    /// Returns `true` if the file is empty
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Wrapper for a stored file reader
pub struct FileReader {
    reader: BufReader<File>,
    len: u64,
}

impl FileReader {
    /// Creates a new [`FileReader`]
    pub fn new(reader: BufReader<File>, len: u64) -> Self {
        Self { reader, len }
    }

    /// Returns the length of the file when the reader was created
    pub fn len(&self) -> u64 {
        self.len
    }

    /// Returns `true` if the file is empty
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl AsyncRead for FileReader {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        pin!(&mut self.reader).poll_read(cx, buf)
    }
}

impl AsyncSeek for FileReader {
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
