use std::path::Path;

use sqlx::{
    migrate,
    sqlite::{SqliteAutoVacuum, SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};

use crate::{
    common::utils,
    db::{
        DatabaseError, DbRepositories,
        repositories::{AssetsDbRepository, FilesDbRepository, SidecarsDbRepository},
    },
};

/// SQLite database migrator
///
/// Uses migrations from the `/core/migrations` directory
static MIGRATOR: sqlx::migrate::Migrator = migrate!();

/// An opened SQLite database
///
/// Provides access to the database through a connection pool
#[derive(Clone)]
pub struct DatabaseConnection {
    pool: sqlx::SqlitePool,
}

impl DatabaseConnection {
    /// Opens an [`DatabaseConnection`] from a file at the specified path
    ///
    /// Creates the database file and its parent directories if they do not exist
    pub async fn open(path: impl AsRef<Path>, max_conn: u32) -> Result<Self, DatabaseError> {
        Self::_open(path.as_ref(), max_conn).await
    }

    /// Initializes the repository context using the current database connection
    pub fn init_repos(&self) -> DbRepositories {
        DbRepositories {
            assets: AssetsDbRepository::new(self.pool.clone()),
            files: FilesDbRepository::new(self.pool.clone()),
            sidecars: SidecarsDbRepository::new(self.pool.clone()),
        }
    }

    /// Applies migrations to an open database
    pub async fn migrate(&self) -> Result<(), DatabaseError> {
        MIGRATOR
            .run(&self.pool)
            .await
            .map_err(|e| DatabaseError::Sqlx(sqlx::Error::Migrate(Box::new(e))))
    }

    async fn _open(path: &Path, max_conn: u32) -> Result<Self, DatabaseError> {
        utils::fs::create_parents(path).await?;

        let pool = SqlitePoolOptions::new()
            .max_connections(max_conn)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(path)
                    .create_if_missing(true)
                    .auto_vacuum(SqliteAutoVacuum::Incremental)
                    .journal_mode(SqliteJournalMode::Wal),
            )
            .await?;

        Ok(DatabaseConnection { pool })
    }
}
