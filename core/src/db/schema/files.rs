use std::time::Duration;

use imfield_snowflake::FlakeIdStr;
use sqlx::prelude::FromRow;

use crate::{
    domains::FileStatus,
    files::{mime::MimeType, storage::FileStoragePath},
};

#[derive(FromRow, Clone)]
pub struct FileSchema {
    pub id: FlakeIdStr,
    pub status: FileStatus,
    pub original_filename: Option<String>,
    pub sha256_checksum: Vec<u8>,
    pub path: FileStoragePath,
    pub size_bytes: u64,
    pub duration: Option<Duration>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub mimetype: MimeType,
}
