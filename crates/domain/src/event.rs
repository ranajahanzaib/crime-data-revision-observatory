//! Historical revision event ledger models and field differences.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// Historical Revision Event Type.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RevisionEventType {
    /// Baseline record observed during initial bootstrap.
    BaselineObserved,
    /// Previously unobserved record discovered after baseline.
    RecordAdded,
    /// One or more substantive fields changed.
    RecordModified,
    /// Only source metadata/timestamp changed without substantive business modifications.
    MetadataUpdated,
    /// Record absent during a qualifying complete reconciliation scan.
    MissingCandidate,
    /// Absence confirmed according to multi-scan reconciliation policy.
    MissingConfirmed,
    /// Previously missing record observed again in source.
    RecordReappeared,
}

impl RevisionEventType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::BaselineObserved => "BASELINE_OBSERVED",
            Self::RecordAdded => "RECORD_ADDED",
            Self::RecordModified => "RECORD_MODIFIED",
            Self::MetadataUpdated => "METADATA_UPDATED",
            Self::MissingCandidate => "MISSING_CANDIDATE",
            Self::MissingConfirmed => "MISSING_CONFIRMED",
            Self::RecordReappeared => "RECORD_REAPPEARED",
        }
    }
}

/// Categorization of changes in a revision event.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RevisionCategory {
    Classification,
    Geographic,
    Status,
    Temporal,
    Metadata,
    Structural,
}

impl RevisionCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Classification => "CLASSIFICATION",
            Self::Geographic => "GEOGRAPHIC",
            Self::Status => "STATUS",
            Self::Temporal => "TEMPORAL",
            Self::Metadata => "METADATA",
            Self::Structural => "STRUCTURAL",
        }
    }
}

/// Confidence status of the observed revision event.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConfidenceStatus {
    High,
    Provisional,
    Uncertain,
}

impl ConfidenceStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::High => "HIGH",
            Self::Provisional => "PROVISIONAL",
            Self::Uncertain => "UNCERTAIN",
        }
    }
}

/// Field difference type.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ChangeType {
    Modified,
    Added,
    Removed,
}

impl ChangeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Modified => "MODIFIED",
            Self::Added => "ADDED",
            Self::Removed => "REMOVED",
        }
    }
}

/// Detailed difference for an individual field.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct FieldDifference {
    pub event_id: Uuid,
    pub record_id: String,
    pub field_name: String,
    pub field_type: String,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub change_type: ChangeType,
    pub observed_at: DateTime<Utc>,
}

/// Core Revision Event in the append-only historical ledger.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct RevisionEvent {
    pub event_id: Uuid,
    pub dataset_id: String,
    pub record_id: String,
    pub event_type: RevisionEventType,
    pub event_sequence: i64,
    pub sync_run_id: Uuid,
    pub previous_version_id: Option<Uuid>,
    pub current_version_id: Uuid,
    pub previous_payload_hash: Option<String>,
    pub current_payload_hash: String,
    pub source_updated_at_before: Option<DateTime<Utc>>,
    pub source_updated_at_after: DateTime<Utc>,
    pub detected_at: DateTime<Utc>,
    pub observed_at: DateTime<Utc>,
    pub incident_date: Option<DateTime<Utc>>,
    pub changed_field_count: usize,
    pub revision_categories: Vec<RevisionCategory>,
    pub schema_version: String,
    pub confidence_status: ConfidenceStatus,
}
