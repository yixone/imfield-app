use std::time::Duration;

use imfield_snowflake::FlakeIdStr;

use crate::files::{MimeType, StoragePath};

/// A derivative of a file, used for display in the interface
#[derive(Debug)]
pub struct Sidecar {
    /// Identifier of the file for which the sidecar was created
    pub file_id: FlakeIdStr,
    /// Sidecar variant
    pub kind: SidecarKind,
    /// Path to the sidecar file in the application's storage
    pub path: StoragePath,
    /// Size of the sidecar file in bytes
    pub size_bytes: u64,
    /// Sidecar duration (if available)
    pub duration: Option<Duration>,
    /// Sidecar width and height (if available)
    pub dimension: Option<(u32, u32)>,
    /// Sidecar MIME type
    pub mimetype: MimeType,
}

pub const THUMBNAIL_WIDTH: u32 = 400;

pub const LOOP_PREVIEW_WIDTH: u32 = 600;
pub const LOOP_PREVIEW_DURATION: Duration = Duration::from_secs(5);

/// Sidecar type
#[derive(Debug)]
pub enum SidecarKind {
    Thumbnail,
    LoopPreview,
}
