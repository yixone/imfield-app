use chrono::Utc;

use crate::{db::DatabaseError, domains::Asset};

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
}
