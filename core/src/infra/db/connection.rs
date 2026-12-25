use std::path::PathBuf;

pub struct DatabaseConfig {
    pub max_connections: usize,
    pub use_auto_vacuum: bool,
    pub db_file: PathBuf,
}

#[derive(Clone)]
pub struct DatabaseConnection {
    // todo!
}
