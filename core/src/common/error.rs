use std::panic::Location;

use crate::{db, files::storage};

pub struct ImfieldError {
    pub kind: ImfieldErrorKind,
    pub location: &'static Location<'static>,
}

impl ImfieldError {
    #[track_caller]
    pub fn new(kind: ImfieldErrorKind) -> Self {
        ImfieldError {
            kind,
            location: Location::caller(),
        }
    }

    #[track_caller]
    pub fn other<E: std::error::Error + Send + 'static>(err: E) -> Self {
        ImfieldError::new(ImfieldErrorKind::Other(Box::new(err)))
    }
}

pub enum ImfieldErrorKind {
    Storage(storage::FileStorageError),

    Database(db::DatabaseError),

    Io(std::io::Error),

    Other(Box<dyn std::error::Error + Send + 'static>),
}
