use std::collections::HashSet;

use chrono::{DateTime, Utc};
use imfield_snowflake::FlakeId;

use crate::{
    common::types::Color,
    domains::{File, Sidecar, sidecar::SidecarKind},
    files::mime::MimeKind,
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
    pub thumbhash: Option<Vec<u8>>,

    pub file: File,
    pub sidecars: Vec<Sidecar>,

    pub title: Option<String>,
    pub caption: Option<String>,
    pub source_url: Option<String>,

    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,

    pub parent_id: Option<FlakeId>,
}

impl Asset {
    /// Creates a new [`Asset`]
    pub fn new_pending(
        id: FlakeId,
        file: File,
        title: Option<String>,
        caption: Option<String>,
        source_url: Option<String>,
        parent_id: Option<FlakeId>,
    ) -> Self {
        Asset {
            id,
            color: None,
            thumbhash: None,
            file,
            sidecars: Vec::new(),
            title,
            caption,
            source_url,
            created_at: Utc::now(),
            updated_at: None,
            deleted_at: None,
            parent_id,
        }
    }

    pub fn has_meta(&self) -> bool {
        if !self.file.has_meta() {
            return false;
        }

        if (self.mimekind().is_image() || self.mimekind().is_video())
            && !(self.color.is_some() && self.thumbhash.is_some())
        {
            return false;
        }

        true
    }

    pub fn has_sidecars(&self) -> bool {
        if !self.file.use_sidecars {
            return false;
        }

        let mime = self.mimekind();

        if mime.is_unknown() {
            return false;
        }

        let kinds = self.sidecar_kinds();

        if mime.is_image() {
            return kinds.contains(&SidecarKind::Thumbnail);
        }
        if mime.is_video() {
            return kinds.contains(&SidecarKind::Thumbnail)
                && kinds.contains(&SidecarKind::LoopPreview);
        }

        false
    }

    /// Returns `true` if this asset is marked as deleted
    #[inline]
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    #[inline]
    pub fn mimekind(&self) -> MimeKind {
        self.file.mimekind()
    }

    /// Returns `true` if this asset's file is unavailable for display
    #[inline]
    pub fn is_file_offline(&self) -> bool {
        self.file.status.is_missing() || self.file.status.is_corrupted()
    }

    /// Returns the kinds of all sidecars for this asset
    #[inline]
    pub fn sidecar_kinds(&self) -> HashSet<SidecarKind> {
        self.sidecars.iter().map(|s| s.kind).collect()
    }
}
