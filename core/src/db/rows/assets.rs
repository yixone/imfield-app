use std::time::Duration;

use chrono::{DateTime, Utc};
use imfield_snowflake::{FlakeId, FlakeIdStr};
use sqlx::prelude::FromRow;

use crate::{
    common::types::Color,
    db::rows::{FileRow, SidecarRow},
    domains::{Asset, AssetJobsState, AssetUploadingError, AssetUploadingState, File, Sidecar},
};

#[derive(FromRow, Clone)]
pub struct AssetRow {
    pub id: FlakeId,
    pub color: Option<Color>,
    pub thumbhash: Option<Vec<u8>>,
    pub file_id: FlakeIdStr,
    pub title: Option<String>,
    pub caption: Option<String>,
    pub source_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub processed_at: Option<DateTime<Utc>>,
    pub parent_asset_id: Option<FlakeId>,
}

impl AssetRow {
    pub fn into_domain(
        self,
        f: FileRow,
        s: Vec<SidecarRow>,
        u: Option<AssetUploadingRow>,
    ) -> Asset {
        Asset {
            id: self.id,
            color: self.color,
            thumbhash: self.thumbhash,
            file: File {
                id: f.id,
                status: f.status,
                use_sidecars: f.use_sidecars,
                original_filename: f.original_filename,
                sha256_checksum: f.sha256_checksum,
                path: f.path,
                size_bytes: f.size_bytes,
                duration: f.duration_ms.map(|d| Duration::from_millis(d as u64)),
                dimension: match (f.width, f.height) {
                    (Some(w), Some(h)) => Some((w, h)),
                    _ => None,
                },
                mimetype: f.mimetype,
            },
            sidecars: s
                .into_iter()
                .map(|s| Sidecar {
                    file_id: s.file_id,
                    kind: s.kind,
                    path: s.path,
                    size_bytes: s.size_bytes,
                    duration: s.duration_ms.map(|d| Duration::from_millis(d as u64)),
                    dimension: match (s.width, s.height) {
                        (Some(w), Some(h)) => Some((w, h)),
                        _ => None,
                    },
                    mimetype: s.mimetype,
                    created_at: s.created_at,
                })
                .collect(),
            title: self.title,
            caption: self.caption,
            source_url: self.source_url,
            created_at: self.created_at,
            updated_at: self.updated_at,
            deleted_at: self.deleted_at,
            parent_id: self.parent_asset_id,
            uploading_state: u.and_then(|u| AssetUploadingState::from_string(&u.state, u.error)),
        }
    }
}

#[derive(FromRow, Clone)]
pub struct AssetJobsRow {
    pub asset_id: FlakeId,
    pub meta_extracted_at: Option<DateTime<Utc>>,
    pub sidecars_generated_at: Option<DateTime<Utc>>,
}

impl AssetJobsRow {
    pub fn into_domain(self) -> AssetJobsState {
        AssetJobsState {
            id: self.asset_id,
            meta_extracted_at: self.meta_extracted_at,
            sidecars_generated_at: self.sidecars_generated_at,
        }
    }
}

#[derive(FromRow, Clone)]
pub struct AssetUploadingRow {
    pub asset_id: FlakeId,
    pub created_at: DateTime<Utc>,
    pub state: String,
    pub error: Option<AssetUploadingError>,
}
