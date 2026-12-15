use imfield_snowflake::FlakeIdStr;

use crate::{
    common::{errors::FileStorageError, utils},
    domains::sidecar::SidecarKind,
};

const ORIGINALS_DIR: &str = "originals";
const SIDECARS_DIR: &str = "sidecars";

/// A relative path identifying a file within the storage
#[derive(Debug, Clone)]
pub struct StoragePath(String);

impl StoragePath {
    /// Returns the storage key as a string slice
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the name of the file pointed to by the path
    pub fn file_name(&self) -> Option<&str> {
        self.0.rsplit('/').next().filter(|s| !s.is_empty())
    }

    /// Returns the parent path for the current path
    pub fn parent(&self) -> Option<Self> {
        self.0
            .rsplit_once('/')
            .map(|(p, ..)| StoragePath(p.to_owned()))
    }

    /// Sets the filename (if possible)
    pub fn set_file_name(&mut self, name: impl AsRef<str>) {
        if let Some(p) = self.parent() {
            *self = p.push(name)
        } else {
            *self = StoragePath(name.as_ref().to_string());
        }
    }

    /// Appends a segment to the storage path
    pub fn push(&self, seg: impl AsRef<str>) -> Self {
        let mut path = self.0.clone();
        let seg = seg.as_ref();

        if !seg.starts_with('/') {
            path.push('/');
        }

        path.push_str(seg);

        StoragePath(path)
    }
}

impl std::fmt::Display for StoragePath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl AsRef<StoragePath> for StoragePath {
    fn as_ref(&self) -> &StoragePath {
        self
    }
}

/// Defines the directory layout used to organize stored files
///
/// Original files and sidecars are distributed across directories
pub struct StorageLayout;

impl StorageLayout {
    /// Returns the storage path for an original file
    ///
    /// The file is stored under a two-level directory structure.
    /// Both directory segments are derived from the base62-encoded
    /// SplitMix64 transformation of the snowflake id
    ///
    /// The original ID is preserved as the file name
    pub fn original(id: &FlakeIdStr) -> StoragePath {
        let mixed = mix_flake(id);
        StoragePath(format!(
            "{ORIGINALS_DIR}/{}/{}/{}",
            &mixed[..2],
            &mixed[2..4],
            id
        ))
    }

    /// Returns the storage path for a sidecar file
    ///
    /// Each sidecar is identified by its file ID and [`SidecarKind`]
    pub fn sidecar(id: &FlakeIdStr, kind: SidecarKind) -> StoragePath {
        let mixed = mix_flake(id);
        StoragePath(format!(
            "{SIDECARS_DIR}/{}/{}/{}/{}",
            &mixed[..2],
            &mixed[2..4],
            id,
            kind.as_str()
        ))
    }

    /// Creates a temporary path based on the specified storage path
    ///
    /// The original file name is prefixed with `~` and suffixed with random
    /// identifier to produce an unique temporary file name
    pub fn temp_path(mut p: StoragePath) -> Result<StoragePath, FileStorageError> {
        let suffix = imfield_base62::random_str(6);
        let temp_name = p
            .file_name()
            .map(|p| format!("~{}-{}", p, suffix))
            .ok_or(FileStorageError::InvalidPath)?;

        p.set_file_name(temp_name);
        Ok(p)
    }
}

/// Applies `splitmix64` to the `flakeid` to achieve a uniform distribution.
///
/// Since `flakeid` is based on a timestamp,
/// its distribution would otherwise be non-uniform and time-dependent
fn mix_flake(id: &FlakeIdStr) -> String {
    let decoded = imfield_base62::decode(id).expect("FlakeIdStr must be safe to decode");
    let mixed = utils::hash::splitmix64(decoded);
    imfield_base62::encode(mixed)
}
