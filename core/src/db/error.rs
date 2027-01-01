#[derive(Debug)]
pub enum DatabaseError {
    RowDecodingFailed,

    /// `Sqlx` crate error
    Sqlx(sqlx::Error),

    /// IO Error
    Io(std::io::Error),
}

impl From<sqlx::Error> for DatabaseError {
    fn from(err: sqlx::Error) -> Self {
        DatabaseError::Sqlx(err)
    }
}

impl From<std::io::Error> for DatabaseError {
    fn from(err: std::io::Error) -> Self {
        DatabaseError::Io(err)
    }
}
