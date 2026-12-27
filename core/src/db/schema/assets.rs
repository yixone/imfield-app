use chrono::{DateTime, Utc};
use imfield_snowflake::{FlakeId, FlakeIdStr};
use sea_query::enum_def;
use sqlx::{Row, prelude::FromRow, sqlite::SqliteRow};

use crate::{
    common::types::Color,
    db::utils::{FromRowPrefixed, IdenExt, prefix_col},
    domains::asset::AssetState,
};

#[derive(FromRow)]
#[enum_def]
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

impl IdenExt for AssetSchemaIden {
    const TABLE_NAME: &'static str = "assets";

    fn all() -> Vec<Self> {
        vec![
            Self::Id,
            Self::Color,
            Self::Thumbhash,
            Self::FileId,
            Self::Title,
            Self::Caption,
            Self::SourceUrl,
            Self::State,
            Self::ParentId,
            Self::DuplicateOf,
            Self::CreatedAt,
            Self::UpdatedAt,
            Self::DeletedAt,
        ]
    }
}

impl FromRowPrefixed for AssetSchemaIden {
    fn from_row_prefixed(row: &SqliteRow, p: &str) -> sqlx::Result<Self> {
        todo!()
    }

    fn is_present(row: &SqliteRow, p: &str) -> sqlx::Result<bool> {
        row.try_get::<Option<FlakeId>, _>(&*prefix_col(AssetSchemaIden::Id, p))
            .map(|r| r.is_some())
    }
}
