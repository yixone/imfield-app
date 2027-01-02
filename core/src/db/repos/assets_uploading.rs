use chrono::Utc;
use imfield_snowflake::FlakeId;

use crate::{
    db::{DatabaseError, rows::AssetUploadingRow},
    domains::AssetUploadingState,
};

pub struct AssetsUploadingRepository {
    db: sqlx::SqlitePool,
}

impl AssetsUploadingRepository {
    pub fn new(db: sqlx::SqlitePool) -> Self {
        Self { db }
    }

    pub async fn insert(
        &self,
        asset_id: FlakeId,
        state: AssetUploadingState,
    ) -> Result<(), DatabaseError> {
        let mut tx = self.db.begin().await?;

        let (state, error) = state.as_str();
        sqlx::query(
            "
            INSERT INTO asset_uploading (
                asset_id, created_at,
                state, error
            )
            VALUES (
                ?, ?,
                ?, ?
            )
            ",
        )
        .bind(asset_id)
        .bind(Utc::now())
        .bind(state)
        .bind(error)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(())
    }

    pub async fn get_by_id(
        &self,
        id: FlakeId,
    ) -> Result<Option<AssetUploadingState>, DatabaseError> {
        let mut conn = self.db.acquire().await?;

        let row = sqlx::query_as::<_, AssetUploadingRow>(
            "
            SELECT * FROM asset_uploading
            WHERE asset_id = ?
            ",
        )
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        let state = AssetUploadingState::from_string(&row.state, row.error);
        Ok(state)
    }

    pub async fn update(
        &self,
        id: FlakeId,
        state: AssetUploadingState,
    ) -> Result<AssetUploadingState, DatabaseError> {
        let mut tx = self.db.begin().await?;

        let (state, error) = state.as_str();

        let row = sqlx::query_as::<_, AssetUploadingRow>(
            "
            UPDATE asset_uploading
            SET state = ?, error = ?
            WHERE asset_id = ?
            RETURNING *
            ",
        )
        .bind(state)
        .bind(error)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        let state = AssetUploadingState::from_string(&row.state, row.error)
            .ok_or(DatabaseError::RowDecodingFailed)?;

        Ok(state)
    }

    pub async fn remove(&self, id: FlakeId) -> Result<bool, DatabaseError> {
        let mut tx = self.db.begin().await?;

        let res = sqlx::query(
            "
            DELETE FROM asset_uploading
            WHERE asset_id = ?
            ",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(res.rows_affected() != 0)
    }
}
