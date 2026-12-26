pub struct SidecarsDbRepository {
    pool: sqlx::SqlitePool,
}

impl SidecarsDbRepository {
    pub(crate) fn new(pool: sqlx::SqlitePool) -> Self {
        Self { pool }
    }
}
