use crate::{db::DatabaseError, domains::Asset};

pub struct AssetsRepository {
    db: sqlx::SqlitePool,
}

impl AssetsRepository {
    pub async fn insert(&self, asset: &Asset) -> Result<(), DatabaseError> {
        let mut tx = self.db.begin().await?;

        // TODO!

        tx.commit().await?;

        Ok(())
    }
}
