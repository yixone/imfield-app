use chrono::Duration;
use imfield_db_utils_macro::DbSchema;
use imfield_snowflake::FlakeIdStr;
use sqlx::prelude::FromRow;

use crate::{
    domains::sidecar::SidecarKind,
    files::{mime::MimeType, storage::FileStoragePath},
};

#[derive(FromRow, DbSchema)]
#[schema(name = "sidecars")]
pub struct SidecarSchema {
    pub file_id: FlakeIdStr,
    pub kind: SidecarKind,
    pub path: FileStoragePath,
    pub size_bytes: u64,
    pub duration: Option<Duration>,
    pub dimension: Option<(u32, u32)>,
    pub mimetype: MimeType,
}
