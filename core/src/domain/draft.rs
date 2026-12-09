use chrono::{DateTime, Utc};
use imfield_snowflake::FlakeId;

use crate::domain::File;

#[derive(Debug)]
pub struct AssetDraft {
    pub id: FlakeId,
    pub state: DraftState,
    pub file: File,
    pub dimension: Option<(u32, u32)>,
    pub title: Option<String>,
    pub caption: Option<String>,
    pub source_url: Option<String>,
    pub parent_id: Option<FlakeId>,
    pub duplicate_of: Option<FlakeId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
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
    PublicationError,
}
