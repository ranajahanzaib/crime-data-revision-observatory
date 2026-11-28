//! Snapshot manifest and generation tracking models.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// Durable snapshot manifest published for an atomic generation of the dataset.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct SnapshotManifest {
    pub manifest_id: Uuid,
    pub dataset_id: String,
    pub generation: i64,
    pub observed_at: DateTime<Utc>,
    pub record_count: u64,
    pub revision_event_count: u64,
    pub source_coverage_start: Option<DateTime<Utc>>,
    pub source_coverage_end: Option<DateTime<Utc>>,
    pub reconciliation_status: String,
    pub storage_footprint_bytes: u64,
    pub schema_version: String,
    pub checksum: String,
    pub published_at: DateTime<Utc>,
}
