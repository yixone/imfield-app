use chrono::{DateTime, Utc};
use imfield_snowflake::{FlakeId, FlakeIdStr};
use sqlx::prelude::FromRow;

use crate::common::types::Color;

#[derive(FromRow, Clone)]
pub struct AssetRow {
    pub id: FlakeId,
    pub color: Option<Color>,
    pub thumbhash: Vec<u8>,
    pub file_id: FlakeIdStr,
    pub title: Option<String>,
    pub caption: Option<String>,
    pub source_url: Option<String>,
    pub duplicate_of: Option<FlakeId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub processed_at: Option<DateTime<Utc>>,
    pub parent_asset_id: Option<FlakeId>,
}

#[derive(FromRow, Clone)]
pub struct AssetProcessingRow {
    pub asset_id: FlakeId,
    pub state_kind: String,
    pub failure: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub retries: i32,
}
