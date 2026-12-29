use chrono::{DateTime, Utc};
use imfield_snowflake::FlakeIdStr;
use sqlx::prelude::FromRow;

use crate::{
    domains::sidecar::SidecarKind,
    files::{mime::MimeType, storage::FileStoragePath},
};

#[derive(FromRow, Clone)]
pub struct SidecarRow {
    pub file_id: FlakeIdStr,
    pub kind: SidecarKind,
    pub path: FileStoragePath,
    pub size_bytes: u64,
    pub duration_ms: Option<i64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub mimetype: MimeType,
    pub created_at: DateTime<Utc>,
}
