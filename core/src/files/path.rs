use imfield_snowflake::FlakeIdStr;

use crate::{common::utils, domains::sidecar::SidecarKind};

const DRAFTS_DIR: &str = "drafts";
const ORIGINALS_DIR: &str = "originals";
const SIDECARS_DIR: &str = "sidecars";

/// A relative path identifying a file within the storage
#[derive(Debug, Clone)]
pub struct StoragePath(String);

impl std::fmt::Display for StoragePath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// Defines the directory layout used to organize stored files
///
/// Original files and sidecars are distributed across directories
pub struct StorageLayout;

impl StorageLayout {
    /// Returns the storage path for a temporary draft file
    pub fn draft(id: &FlakeIdStr) -> StoragePath {
        StoragePath(format!("{DRAFTS_DIR}/{}", id))
    }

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
