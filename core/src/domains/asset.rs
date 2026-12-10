use std::collections::HashSet;

use chrono::{DateTime, Utc};
use imfield_snowflake::FlakeId;

use crate::{
    common::types::Color,
    domains::{AssetDraft, File, Sidecar, sidecar::SidecarKind},
};

/// A published asset managed by `imfield`
///
/// An asset represents a single unit of content in the user's library.
/// It combines user-defined metadata with information about its original file
/// and associated derived files
///
/// # Lifecycle
///
/// An asset is created by publishing a successfully processed
/// [`AssetDraft`]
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
    pub state: AssetState,
    pub parent_id: Option<FlakeId>,
    pub duplicate_of: Option<FlakeId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl Asset {
    pub fn from_draft(_: AssetDraft) -> Self {
        todo!()
    }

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

/// Asset lifecycle state
#[derive(Debug, Clone, Copy)]
pub enum AssetState {
    /// The asset has been created and is awaiting processing
    Pending,
    /// The asset is being processed
    Processing,
    /// The asset has been processed and is ready for use
    Ready,
    /// Processing of the asset failed
    Failed,
}

impl AssetState {
    #[inline]
    pub fn is_pending(&self) -> bool {
        matches!(self, AssetState::Pending)
    }

    #[inline]
    pub fn is_processing(&self) -> bool {
        matches!(self, AssetState::Processing)
    }

    #[inline]
    pub fn is_ready(&self) -> bool {
        matches!(self, AssetState::Ready)
    }

    #[inline]
    pub fn is_failed(&self) -> bool {
        matches!(self, AssetState::Failed)
    }
}
