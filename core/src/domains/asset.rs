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

    pub processed_at: Option<DateTime<Utc>>,
    pub processing: Option<AssetProcessing>,
}

impl Asset {
    /// Creates a new [`Asset`] with [`AssetProcessingState::Pending`]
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
            processed_at: None,
            processing: Some(AssetProcessing {
                state: AssetProcessingState::Pending,
                updated_at: None,
                retries: 0,
            }),
            parent_id,
        }
    }

    /// Returns `true` if this asset is in a processing state
    #[inline]
    pub fn is_processing(&self) -> bool {
        self.processing.is_some()
    }

    /// Returns `true` if this asset is marked as deleted
    #[inline]
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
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

/// Asset processing status
///
/// The presence of an entry for an asset indicates that it is being processed
#[derive(Debug, Clone, Copy)]
pub struct AssetProcessing {
    pub state: AssetProcessingState,
    pub updated_at: Option<DateTime<Utc>>,
    pub retries: u32,
}

/// Asset processing state
#[derive(Debug, Clone, Copy)]
pub enum AssetProcessingState {
    Pending,
    Processing,
    Failed(AssetProcessingFailure),
}

impl AssetProcessingState {
    pub fn as_str(&self) -> (&'static str, Option<&'static str>) {
        match self {
            AssetProcessingState::Pending => ("pending", None),
            AssetProcessingState::Processing => ("processing", None),
            AssetProcessingState::Failed(f) => ("failed", Some(f.as_str())),
        }
    }

    pub fn from_string(s: &str, f: Option<&str>) -> Option<Self> {
        match (s, f) {
            ("pending", None) => Some(Self::Pending),
            ("processing", None) => Some(Self::Processing),
            ("failed", Some(e)) => Some(Self::Failed(AssetProcessingFailure::from_string(e))),
            _ => None,
        }
    }
}

/// Asset processing error
#[derive(Debug, Clone, Copy)]
pub enum AssetProcessingFailure {
    /// The image has a resolution that makes it impossible to process
    InvalidDimension,

    /// The asset file size is so large that it cannot be processed
    ///
    /// This is primarily applicable to images,
    /// where loading an excessively large file could clog up the RAM
    TooLargeToProcess,

    /// File corrupted / Unavailable for processing
    BrokenFile,

    /// Processing error unknown
    Unknown,
}

impl AssetProcessingFailure {
    pub fn as_str(&self) -> &'static str {
        match self {
            AssetProcessingFailure::Unknown => "unknown",
            AssetProcessingFailure::InvalidDimension => "invalid_dimension",
            AssetProcessingFailure::BrokenFile => "broken_file",
            AssetProcessingFailure::TooLargeToProcess => "too_large_to_process",
        }
    }

    pub fn from_string(s: &str) -> Self {
        match s {
            "invalid_dimension" => Self::InvalidDimension,
            "too_large_to_process" => Self::TooLargeToProcess,
            "broken_file" => Self::BrokenFile,
            _ => Self::Unknown,
        }
    }
}
