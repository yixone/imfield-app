use std::collections::HashSet;

use chrono::{DateTime, Utc};
use imfield_snowflake::FlakeId;

use crate::{
    common::types::Color,
    domains::{File, Sidecar, sidecar::SidecarKind},
};

/// A published asset managed by `imfield`
///
/// An asset represents a single unit of content in the user's library.
/// It combines user-defined metadata with information about its original file
/// and associated derived files
#[derive(Debug)]
pub struct Asset {
    pub id: FlakeId,
    pub color: Option<Color>,
    pub thumbhash: Vec<u8>,
    pub file: File,
    pub sidecars: Vec<Sidecar>,
    pub title: Option<String>,
    pub caption: Option<String>,
    pub source_url: Option<String>,
    pub parent_id: Option<FlakeId>,
    pub duplicate_of: Option<FlakeId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl Asset {
    #[inline]
    /// Returns true if this asset is a duplicate of another asset
    pub fn is_duplicate(&self) -> bool {
        self.duplicate_of.is_some()
    }

    #[inline]
    /// Returns true if this asset has a parent asset
    pub fn has_parent(&self) -> bool {
        self.parent_id.is_some()
    }

    #[inline]
    /// Returns `true` if this asset is marked as deleted
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    #[inline]
    /// Returns `true` if the asset is unavailable for display
    pub fn is_offline(&self) -> bool {
        self.file.status.is_missing() || self.file.status.is_corrupted()
    }

    #[inline]
    pub fn sidecar_kinds(&self) -> HashSet<SidecarKind> {
        self.sidecars.iter().map(|s| s.kind).collect()
    }
}

#[derive(Debug, Clone, Copy)]
pub enum AssetProcessingState {
    Pending,
    Processing,
    Failed(AssetProcessingFailure),
    Ready,
}

#[derive(Debug, Clone, Copy)]
pub enum AssetProcessingFailure {
    Unknown,
}
