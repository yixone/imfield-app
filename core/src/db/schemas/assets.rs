use chrono::{DateTime, Utc};
use imfield_db_utils_macro::DbSchema;
use imfield_snowflake::{FlakeId, FlakeIdStr};
use sqlx::prelude::FromRow;

use crate::{common::types::Color, domains::asset::AssetState};

#[derive(FromRow, DbSchema)]
#[schema(name = "assets")]
pub struct AssetSchema {
    pub id: FlakeId,
    pub color: Option<Color>,
    pub thumbhash: Vec<u8>,
    pub file_id: FlakeIdStr,
    pub title: Option<String>,
    pub caption: Option<String>,
    pub source_url: Option<String>,
    pub state: AssetState,
    pub parent_id: Option<FlakeId>,
    pub duplicate_of: Option<FlakeId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
}
