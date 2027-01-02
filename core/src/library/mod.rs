use std::{path::PathBuf, sync::Arc};

mod builder;
mod config;

pub use builder::LibraryBuilder;
pub use config::ImfieldLibraryConfig;

use crate::{db::DatabaseConnection, files::storage::FileStorage};

pub struct ImfieldLibrary {
    dir: PathBuf,
    config: ImfieldLibraryConfig,

    db: Arc<DatabaseConnection>,
    storage: Arc<FileStorage>,
}

impl ImfieldLibrary {
    pub fn builder<T: Into<PathBuf>>(dir: T) -> LibraryBuilder {
        LibraryBuilder { dir: dir.into() }
    }

    pub fn config(&self) -> &ImfieldLibraryConfig {
        &self.config
    }
}
