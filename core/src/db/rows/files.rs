use imfield_snowflake::FlakeIdStr;
use sqlx::prelude::FromRow;

use crate::{
    domains::FileStatus,
    files::{
        mime::{MimeKind, MimeType},
        storage::FileStoragePath,
    },
};

#[derive(FromRow, Clone)]
pub struct FileRow {
    pub id: FlakeIdStr,
    pub status: FileStatus,
    pub use_sidecars: bool,
    pub original_filename: Option<String>,
    pub sha256_checksum: Vec<u8>,
    pub path: FileStoragePath,
    pub size_bytes: u64,
    pub duration_ms: Option<i64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub mimetype: MimeType,
    pub mimekind: MimeKind,
}
