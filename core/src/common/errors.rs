#[derive(Debug)]
pub enum FileStorageError {
    /// The file at the specified path was not found in the storage
    FileNotFound,

    /// A file at the specified path already exists in the storage
    AlreadyExists,

    /// The path leads outside the storage directory
    /// or has an incorrect structure
    InvalidPath,

    /// The start/end of the seek operation falls outside the file boundaries
    InvalidSeek,

    /// There is not enough free disk space on the
    /// file storage for the file being uploaded
    NoSpace,

    /// IO Error
    Io(std::io::Error),
}
