use std::time::Duration;

use imfield_snowflake::FlakeIdStr;

use crate::files::{MimeType, StoragePath};

pub const THUMBNAIL_WIDTH: u32 = 400;

pub const LOOP_PREVIEW_WIDTH: u32 = 600;
pub const LOOP_PREVIEW_DURATION: Duration = Duration::from_secs(5);

/// A derivative of a file, used for display in the interface
#[derive(Debug)]
pub struct Sidecar {
    pub file_id: FlakeIdStr,
    pub kind: SidecarKind,
    pub path: StoragePath,
    pub size_bytes: u64,
    pub duration: Option<Duration>,
    pub dimension: Option<(u32, u32)>,
    pub mimetype: MimeType,
}

/// Sidecar type
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
