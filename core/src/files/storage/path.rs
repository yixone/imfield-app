use imfield_snowflake::FlakeIdStr;

use crate::{common::utils, domains::sidecar::SidecarKind};

const FILES_DIR: &str = "originals";
const TEMP_DIR: &str = "temp";

/// A relative path identifying a file within the `file storage`
#[derive(Debug, Clone, sqlx::Type)]
#[sqlx(transparent)]
pub struct FileStoragePath(String);

impl FileStoragePath {
    /// Returns the storage key as a string slice
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the storage path for an original file
    ///
    /// The file is stored under a two-level directory structure.
    /// Both directory segments are derived from the base62-encoded
    /// SplitMix64 transformation of the snowflake id
    ///
    /// The original ID is preserved as the file name
    pub fn new_original(id: &FlakeIdStr) -> FileStoragePath {
        FileStoragePath::sharded(id).push("original")
    }

    /// Returns the storage path for a sidecar file
    ///
    /// Each sidecar is identified by its file ID and [`SidecarKind`]
    pub fn new_sidecar(id: &FlakeIdStr, kind: SidecarKind) -> FileStoragePath {
        FileStoragePath::sharded(id).push(kind.as_str())
    }

    /// Creates a new temporary path
    pub fn new_temp() -> FileStoragePath {
        let rand = imfield_base62::random_str(8);
        FileStoragePath(TEMP_DIR.into()).push(format!("~{rand}"))
    }

    fn sharded(id: &FlakeIdStr) -> FileStoragePath {
        let mixed = mix_flake(id);
        FileStoragePath(format!(
            "{FILES_DIR}/{}/{}/{}",
            &mixed[..2],
            &mixed[2..4],
            id
        ))
    }

    /// Appends a segment
    fn push(&self, seg: impl AsRef<str>) -> Self {
        let mut path = self.0.clone();
        let seg = seg.as_ref();

        if !seg.starts_with('/') {
            path.push('/');
        }

        path.push_str(seg);

        FileStoragePath(path)
    }
}

impl std::fmt::Display for FileStoragePath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl AsRef<FileStoragePath> for FileStoragePath {
    fn as_ref(&self) -> &FileStoragePath {
        self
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
