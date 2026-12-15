#[derive(Debug)]
pub enum FileStorageError {
    /// The file at the specified path was not found in the storage
    FileNotFound,

    /// A file at the specified path already exists in the storage
    AlreadyExists,

    /// The path has an incorrect structure
    InvalidPath,

    /// The start/end of the seek operation falls outside the file boundaries
    InvalidSeek,

    /// There is not enough free disk space on the
    /// file storage for the file being uploaded
    NoSpace,

    /// IO Error
    Io(std::io::Error),
}

impl From<std::io::Error> for FileStorageError {
    fn from(err: std::io::Error) -> Self {
        FileStorageError::Io(err)
    }
}
