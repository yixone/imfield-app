use std::time::Duration;

use imfield_snowflake::FlakeIdStr;

use crate::files::{
    mime::{MimeKind, MimeType},
    storage::FileStoragePath,
};

/// Represents the original file uploaded to the storage
///
/// For file derivatives used in the interface, see [`crate::domains::Sidecar`]
#[derive(Debug)]
pub struct File {
    pub id: FlakeIdStr,
    pub status: FileStatus,
    /// If `true`, sidecars can be generated for this file
    pub use_sidecars: bool,
    pub original_filename: Option<String>,
    pub sha256_checksum: Vec<u8>,
    pub path: FileStoragePath,
    pub size_bytes: u64,
    pub duration: Option<Duration>,
    pub dimension: Option<(u32, u32)>,
    pub mimetype: MimeType,
}

impl File {
    /// Creates a new [`File`]
    pub fn new(id: FlakeIdStr, data: NewFileData) -> Self {
        let path = FileStoragePath::new_original(&id);

        File {
            id,
            status: FileStatus::Available,
            use_sidecars: (data.mimetype.is_image() || data.mimetype.is_video()),
            original_filename: data.original_filename,
            sha256_checksum: data.sha256_checksum,
            path,
            size_bytes: data.size_bytes,
            duration: None,
            dimension: None,
            mimetype: data.mimetype,
        }
    }

    pub fn has_meta(&self) -> bool {
        match self.mimekind() {
            MimeKind::Image => self.dimension.is_some(),
            MimeKind::Video => self.dimension.is_some() && self.duration.is_some(),
            MimeKind::Unknown => true,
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
#[derive(Debug, Clone, Copy, sqlx::Type)]
pub enum FileStatus {
    /// The file exists and is available in the storage
    Available,
    /// The file blob is missing from the storage
    Missing,
    /// The file is corrupted in the storage
    Corrupted,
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
}

pub struct NewFileData {
    pub original_filename: Option<String>,
    pub sha256_checksum: Vec<u8>,
    pub size_bytes: u64,
    pub mimetype: MimeType,
}
