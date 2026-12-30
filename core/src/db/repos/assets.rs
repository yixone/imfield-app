use chrono::Utc;
use imfield_db_utils::{IndexableVec, QueryBuilderExt};
use imfield_snowflake::FlakeId;
use sqlx::{QueryBuilder, SqliteConnection};

use crate::{
    db::{
        DatabaseError,
        rows::{AssetProcessingRow, AssetRow, FileRow, SidecarRow},
    },
    domains::Asset,
};

pub struct AssetsRepository {
    db: sqlx::SqlitePool,
}

impl AssetsRepository {
    pub async fn insert(&self, asset: &Asset) -> Result<(), DatabaseError> {
        let mut tx = self.db.begin().await?;

        // Note: Fields that are calculated after an asset is loaded are not listed
        let file = &asset.file;
        sqlx::query(
            "
            INSERT INTO files (
                id, status, original_filename,
                sha256_checksum, path,
                size_bytes,
                mimetype, mimekind
            )
            VALUES (
                ?, ?, ?,
                ?, ?,
                ?,
                ?, ?
            )
            ",
        )
        .bind(&file.id)
        .bind(file.status)
        .bind(&file.original_filename)
        .bind(&file.sha256_checksum)
        .bind(&file.path)
        .bind(file.size_bytes as i64)
        .bind(file.mimetype)
        .bind(file.mimekind())
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            "
            INSERT INTO assets (
                id, file_id,
                title, caption, source_url,
                created_at,
                parent_asset_id
            ) 
            VALUES (
                ?, ?,
                ?, ?, ?,
                ?,
                ?
            )
            ",
        )
        .bind(asset.id)
        .bind(&file.id)
        .bind(&asset.title)
        .bind(&asset.caption)
        .bind(&asset.source_url)
        .bind(asset.created_at)
        .bind(asset.parent_id)
        .execute(&mut *tx)
        .await?;

        if let Some(processing) = &asset.processing {
            sqlx::query(
                "
                INSERT INTO asset_processing (
                    asset_id, state_kind, created_at, retries
                )
                VALUES (
                    ?, ?, ?, ?
                )
                ",
            )
            .bind(asset.id)
            .bind(processing.state.as_str().0)
            .bind(Utc::now())
            .bind(processing.retries)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;

        Ok(())
    }

    pub async fn get_by_id(&self, id: FlakeId) -> Result<Option<Asset>, DatabaseError> {
        self.get_by_ids_many(&[id])
            .await
            .map(|r| r.into_iter().next())
    }

    pub async fn get_by_ids_many(&self, ids: &[FlakeId]) -> Result<Vec<Asset>, DatabaseError> {
        if ids.is_empty() {
            return Ok(vec![]);
        }

        let mut conn = self.db.acquire().await?;

        let rows = {
            let mut qb = QueryBuilder::new("SELECT * FROM assets WHERE id IN ");
            qb.push_bind_tuple(ids);
            qb.build_query_as::<AssetRow>()
                .fetch_all(&mut *conn)
                .await?
        };

        fetch_domain_by_asset_rows(rows, &mut conn).await
    }
}

// NOTE: At some point, domain assembly will be optimized...
async fn fetch_domain_by_asset_rows(
    rows: Vec<AssetRow>,
    conn: &mut SqliteConnection,
) -> Result<Vec<Asset>, DatabaseError> {
    if rows.is_empty() {
        return Ok(vec![]);
    }

    let asset_ids = rows.iter().map(|r| r.id);
    let file_ids = rows.iter().map(|r| &r.file_id);

    // Fetches asset processing states
    let processing = {
        let mut qb = QueryBuilder::new("SELECT * FROM asset_processing WHERE asset_id IN ");
        qb.push_bind_tuple(asset_ids);
        qb.build_query_as::<AssetProcessingRow>()
            .fetch_all(&mut *conn)
            .await?
    }
    .try_index(|p| p.asset_id);

    // Fetches asset files
    let files = {
        let mut qb = QueryBuilder::new("SELECT * FROM files WHERE id IN ");
        qb.push_bind_tuple(file_ids.clone());
        qb.build_query_as::<FileRow>().fetch_all(&mut *conn).await?
    }
    .try_index(|f| f.id.clone());

    // Fetches asset sidecars
    let sidecars = {
        let mut qb = QueryBuilder::new("SELECT * FROM sidecars WHERE file_id IN ");
        qb.push_bind_tuple(file_ids);
        qb.build_query_as::<SidecarRow>()
            .fetch_all(&mut *conn)
            .await?
    }
    .try_index_group(|s| s.file_id.clone());

    // Collects all rows into domains
    Ok(rows
        .into_iter()
        .filter_map(|asset| {
            let file = files.get(&asset.file_id).cloned()?;
            let sidecars = sidecars.get(&asset.file_id).cloned().unwrap_or_default();
            let processing = processing.get(&asset.id).cloned();
            Some(asset.into_domain(file, sidecars, processing))
        })
        .collect())
}
