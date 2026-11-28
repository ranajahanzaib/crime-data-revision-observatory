//! Synchronization and Reconciliation operational domain models.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// Operational status of a background or CLI synchronization run.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RunStatus {
    Queued,
    Running,
    Completed,
    CompletedWithWarnings,
    Failed,
    Interrupted,
}

impl RunStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Queued => "QUEUED",
            Self::Running => "RUNNING",
            Self::Completed => "COMPLETED",
            Self::CompletedWithWarnings => "COMPLETED_WITH_WARNINGS",
            Self::Failed => "FAILED",
            Self::Interrupted => "INTERRUPTED",
        }
    }
}

/// Type of synchronization run.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SyncRunType {
    Bootstrap,
    Incremental,
    Reconciliation,
    DemoSimulation,
}

impl SyncRunType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Bootstrap => "BOOTSTRAP",
            Self::Incremental => "INCREMENTAL",
            Self::Reconciliation => "RECONCILIATION",
            Self::DemoSimulation => "DEMO_SIMULATION",
        }
    }
}

/// Metadata and audit record for a synchronization execution.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct SyncRun {
    pub run_id: Uuid,
    pub dataset_id: String,
    pub run_type: SyncRunType,
    pub status: RunStatus,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<i64>,
    pub high_water_mark_before: Option<DateTime<Utc>>,
    pub high_water_mark_after: Option<DateTime<Utc>>,
    pub records_retrieved: u64,
    pub records_accepted: u64,
    pub records_rejected: u64,
    pub records_added: u64,
    pub records_modified: u64,
    pub metadata_updates: u64,
    pub records_unchanged: u64,
    pub bytes_downloaded: u64,
    pub api_requests: u64,
    pub retry_count: u64,
    pub error_message: Option<String>,
}

/// Scope of a reconciliation scan.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReconciliationScope {
    Full,
    Identities,
    Content,
    Partition,
}

impl ReconciliationScope {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Full => "FULL",
            Self::Identities => "IDENTITIES",
            Self::Content => "CONTENT",
            Self::Partition => "PARTITION",
        }
    }
}

/// Detailed record of a reconciliation execution.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct ReconciliationRun {
    pub run_id: Uuid,
    pub dataset_id: String,
    pub scope: ReconciliationScope,
    pub partition_key: Option<String>,
    pub status: RunStatus,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub records_examined: u64,
    pub missing_candidates_detected: u64,
    pub missing_confirmed_detected: u64,
    pub reappeared_records_detected: u64,
    pub silent_modifications_detected: u64,
    pub coverage_ratio: f64,
    pub error_message: Option<String>,
}

/// Data quality incident or quarantined record.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct DataQualityIncident {
    pub incident_id: Uuid,
    pub dataset_id: String,
    pub run_id: Option<Uuid>,
    pub record_id: Option<String>,
    pub rule_name: String,
    pub severity: String,
    pub description: String,
    pub raw_payload: Option<String>,
    pub detected_at: DateTime<Utc>,
}
