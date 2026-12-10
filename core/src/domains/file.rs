use std::time::Duration;

use imfield_snowflake::FlakeIdStr;

use crate::files::{MimeKind, MimeType, StoragePath, path::StorageLayout};

/// Represents the original file uploaded to the storage
///
/// For file derivatives used in the interface, see [`crate::domains::Sidecar`]
#[derive(Debug)]
pub struct File {
    pub id: FlakeIdStr,
    pub status: FileStatus,
    pub original_filename: Option<String>,
    pub sha256_checksum: Vec<u8>,
    pub path: StoragePath,
    pub size_bytes: u64,
    pub duration: Option<Duration>,
    pub dimension: Option<(u32, u32)>,
    pub mimetype: MimeType,
}

impl File {
    /// Creates a new [`File`]
    pub fn new(data: NewFileData, is_temp: bool) -> Self {
        let path = if is_temp {
            StorageLayout::draft(&data.id)
        } else {
            StorageLayout::original(&data.id)
        };

        File {
            id: data.id,
            status: if is_temp {
                FileStatus::Temp
            } else {
                FileStatus::Available
            },
            original_filename: data.original_filename,
            sha256_checksum: data.sha256_checksum,
            path,
            size_bytes: data.size_bytes,
            duration: None,
            dimension: None,
            mimetype: data.mimetype,
        }
    }

    #[inline]
    pub fn mimekind(&self) -> MimeKind {
        self.mimetype.kind()
    }

    #[inline]
    pub fn width(&self) -> Option<u32> {
        self.dimension.map(|(w, _)| w)
    }

    #[inline]
    pub fn height(&self) -> Option<u32> {
        self.dimension.map(|(_, h)| h)
    }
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

pub struct NewFileData {
    pub id: FlakeIdStr,
    pub original_filename: Option<String>,
    pub sha256_checksum: Vec<u8>,
    pub size_bytes: u64,
    pub mimetype: MimeType,
}
