use chrono::Duration;
use imfield_db_utils_macro::DbSchema;
use imfield_snowflake::FlakeIdStr;
use sqlx::prelude::FromRow;

use crate::{
    domains::FileStatus,
    files::{mime::MimeType, storage::FileStoragePath},
};

#[derive(FromRow, DbSchema)]
#[schema(name = "files")]
pub struct FileSchema {
    pub id: FlakeIdStr,
    pub status: FileStatus,
    pub original_filename: Option<String>,
    pub sha256_checksum: Vec<u8>,
    pub path: FileStoragePath,
    pub size_bytes: u64,
    pub duration: Option<Duration>,
    pub dimension: Option<(u32, u32)>,
    pub mimetype: MimeType,
}
