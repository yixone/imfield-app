pub struct AssetsDbRepository {
    pool: sqlx::SqlitePool,
}

impl AssetsDbRepository {
    pub(crate) fn new(pool: sqlx::SqlitePool) -> Self {
        Self { pool }
    }
}
