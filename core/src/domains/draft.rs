use chrono::{DateTime, Duration, Utc};
use imfield_snowflake::{FlakeId, FlakeIdStr};

use crate::domains::{File, file::NewFileData};

pub const DRAFT_RETENTION_TIME: Duration = Duration::days(30);

/// A temporary representation of an asset awaiting publication
///
/// An asset draft is created when new content is accepted to import
///
/// A draft becomes eligible for publication after successful processing
///
/// # Lifecycle
///
/// Drafts process through [`DraftState`] transitions and are automatically
/// removed after their retention period expires
#[derive(Debug)]
pub struct AssetDraft {
    pub id: FlakeId,
    pub auto_publish: bool,
    pub state: DraftState,
    pub file: File,
    pub title: Option<String>,
    pub caption: Option<String>,
    pub source_url: Option<String>,
    pub parent_id: Option<FlakeId>,
    pub duplicate_of: Option<FlakeId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl AssetDraft {
    /// Creates a new [`AssetDraft`]
    pub fn new(id: FlakeId, data: NewAssetDraftData) -> Self {
        AssetDraft {
            id,
            auto_publish: data.auto_publish,
            state: DraftState::Pending,
            file: File::new(data.file_id, data.file_data, true),
            title: data.title,
            caption: data.caption,
            source_url: data.source_url,
            parent_id: data.parent_id,
            duplicate_of: data.duplicate_of,
            created_at: Utc::now(),
            updated_at: None,
        }
    }
}

#[derive(Debug)]
pub enum DraftState {
    /// The draft has been created but has not yet been processed
    Pending,
    /// The draft is being processed
    Processing,
    /// The draft has been processed and is awaiting publication
    AwaitingPublication,
    /// The draft was rejected after processing.
    Rejected,
    /// The draft is being published
    Publishing,
    /// An error occurred while publishing the draft
    PublicationFailed,
}

pub struct NewAssetDraftData {
    pub auto_publish: bool,
    pub file_id: FlakeIdStr,
    pub file_data: NewFileData,
    pub title: Option<String>,
    pub caption: Option<String>,
    pub source_url: Option<String>,
    pub parent_id: Option<FlakeId>,
    pub duplicate_of: Option<FlakeId>,
}
