#[derive(Debug)]
pub enum DatabaseError {
    /// `sqlx` crate error
    Sqlx(sqlx::Error),

    /// `sea-query` error
    Sea(sea_query::error::Error),

    /// IO error
    Io(std::io::Error),
}

impl From<sqlx::Error> for DatabaseError {
    fn from(err: sqlx::Error) -> Self {
        DatabaseError::Sqlx(err)
    }
}

impl From<sea_query::error::Error> for DatabaseError {
    fn from(err: sea_query::error::Error) -> Self {
        DatabaseError::Sea(err)
    }
}

impl From<std::io::Error> for DatabaseError {
    fn from(err: std::io::Error) -> Self {
        DatabaseError::Io(err)
    }
}
