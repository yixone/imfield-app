pub struct FilesDbRepository {
    pool: sqlx::SqlitePool,
}

impl FilesDbRepository {
    pub(crate) fn new(pool: sqlx::SqlitePool) -> Self {
        Self { pool }
    }
}
