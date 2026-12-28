use imfield_db_utils::IdenExt;
use sea_query::{Query, SqliteQueryBuilder};

use crate::{
    db::{DatabaseError, schemas::AssetSchemaIden},
    domains::Asset,
};

pub struct AssetsRepository {
    db: sqlx::SqlitePool,
}

impl AssetsRepository {
    pub async fn insert(&self, a: Asset) -> Result<(), DatabaseError> {
        let (query, values) = Query::insert()
            .into_table(AssetSchemaIden::TABLE)
            .columns(AssetSchemaIden::all())
            .values([a.id.into()])?
            .build(SqliteQueryBuilder);

        todo!()
    }
}
