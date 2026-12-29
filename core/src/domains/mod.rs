//! Core domain models

pub mod asset;

pub mod file;
pub mod sidecar;

pub use asset::{Asset, AssetProcessing, AssetProcessingFailure, AssetProcessingState};
pub use file::{File, FileStatus};
pub use sidecar::Sidecar;
