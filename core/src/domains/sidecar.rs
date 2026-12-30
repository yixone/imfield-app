use std::time::Duration;

use chrono::{DateTime, Utc};
use imfield_snowflake::FlakeIdStr;

use crate::files::{mime::MimeType, storage::FileStoragePath};

pub const THUMBNAIL_WIDTH: u32 = 400;

pub const LOOP_PREVIEW_WIDTH: u32 = 600;
pub const LOOP_PREVIEW_DURATION: Duration = Duration::from_secs(5);

/// A derivative of a file, used for display in the interface
#[derive(Debug)]
pub struct Sidecar {
    pub file_id: FlakeIdStr,
    pub kind: SidecarKind,
    pub path: FileStoragePath,
    pub size_bytes: u64,
    pub duration: Option<Duration>,
    pub dimension: Option<(u32, u32)>,
    pub mimetype: MimeType,
    pub created_at: DateTime<Utc>,
}

impl Sidecar {
    /// Creates a new [`Sidecar`]
    pub fn new(file_id: FlakeIdStr, kind: SidecarKind, data: NewSidecarData) -> Self {
        let path = FileStoragePath::new_sidecar(&file_id, kind);
        Sidecar {
            file_id,
            kind,
            path,
            size_bytes: data.size_bytes,
            duration: data.duration,
            dimension: data.dimension,
            mimetype: data.mimetype,
            created_at: Utc::now(),
        }
    }
}

/// Sidecar type
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, sqlx::Type)]
pub enum SidecarKind {
    /// Reduced-size thumbnail for preview
    Thumbnail,
    /// Looped thumbnail for video preview
    LoopPreview,
}

impl SidecarKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            SidecarKind::Thumbnail => "thumbnail",
            SidecarKind::LoopPreview => "loop_preview",
        }
    }
}

pub struct NewSidecarData {
    pub size_bytes: u64,
    pub duration: Option<Duration>,
    pub dimension: Option<(u32, u32)>,
    pub mimetype: MimeType,
}
