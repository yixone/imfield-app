use std::time::Duration;

use imfield_snowflake::FlakeIdStr;

use crate::files::{MimeType, StoragePath};

/// Represents the original file uploaded to the storage
///
/// For file derivatives used in the interface, see [`crate::domain::Sidecar`]
#[derive(Debug)]
pub struct File {
    /// Unique string identifier for a file
    pub id: FlakeIdStr,
    /// File status in the application storage
    pub status: FileStatus,
    /// Original filename of the file uploaded by the user
    pub orignal_filename: Option<String>,
    /// SHA-256 file checksum
    pub sha256_checksum: Vec<u8>,
    /// Path to a file in the application's storage
    pub path: StoragePath,
    /// File size in bytes
    pub size_bytes: u64,
    /// File duration (if available)
    pub duration: Option<Duration>,
    /// File width and height (if available)
    pub dimension: Option<(u32, u32)>,
    /// File MIME type
    pub mimetype: MimeType,
}

/// File status in the storage
#[derive(Debug, Clone, Copy)]
pub enum FileStatus {
    /// The file exists and is available in the storage
    Available,
    /// The file blob is missing from the storage
    Missing,
    /// The file is corrupted in the storage
    Corrupted,
    /// The file is considered temporary
    Temp,
}

impl FileStatus {
    #[inline]
    /// Returns `true` if the file status is `Available`
    pub fn is_available(&self) -> bool {
        matches!(self, FileStatus::Available)
    }

    #[inline]
    /// Returns `true` if the file status is `Missing`
    pub fn is_missing(&self) -> bool {
        matches!(self, FileStatus::Missing)
    }

    #[inline]
    /// Returns `true` if the file status is `Corrupted`
    pub fn is_corrupted(&self) -> bool {
        matches!(self, FileStatus::Corrupted)
    }

    #[inline]
    /// Returns `true` if the file status is `Temp`
    pub fn is_temp(&self) -> bool {
        matches!(self, FileStatus::Temp)
    }
}
