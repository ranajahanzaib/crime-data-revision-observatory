//! Analytical models and aggregate query responses.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::event::RevisionCategory;

/// High-level overview KPIs for the Revision Observatory.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct OverviewKpi {
    pub current_records: u64,
    pub baseline_records: u64,
    pub total_unique_records: u64,
    pub total_revisions: u64,
    pub substantively_modified_records: u64,
    pub total_field_changes: u64,
    pub record_additions: u64,
    pub metadata_only_updates: u64,
    pub missing_candidates: u64,
    pub confirmed_missing: u64,
    pub reappeared_records: u64,
    pub classification_changes: u64,
    pub geographic_changes: u64,
    pub avg_revisions_per_modified_record: f64,
    pub modified_record_share: f64,
    pub median_detection_lag_seconds: f64,
    pub median_revision_age_days: f64,
    pub monitoring_coverage_days: f64,
    pub last_sync_at: Option<DateTime<Utc>>,
    pub last_reconciliation_at: Option<DateTime<Utc>>,
    pub data_as_of: DateTime<Utc>,
    pub manifest_generation: i64,
    pub is_demonstration: bool,
}

/// Time-bucketed revision activity.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct RevisionTimeSeriesPoint {
    pub bucket: DateTime<Utc>,
    pub additions: u64,
    pub modifications: u64,
    pub metadata_updates: u64,
    pub missing_confirmed: u64,
    pub reappearances: u64,
    pub total_events: u64,
}

/// Field volatility metrics for an individual monitored field.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct FieldVolatilityMetric {
    pub field_name: String,
    pub field_type: String,
    pub is_substantive: bool,
    pub total_changes: u64,
    pub distinct_records_affected: u64,
    pub change_rate_per_record: f64,
    pub null_to_value_transitions: u64,
    pub value_to_null_transitions: u64,
    pub first_changed_at: Option<DateTime<Utc>>,
    pub latest_changed_at: Option<DateTime<Utc>>,
}

/// Top value transition for a field.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct FieldValueTransition {
    pub old_value: String,
    pub new_value: String,
    pub transition_count: u64,
}

/// Directed classification transition.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct ClassificationTransition {
    pub source_classification: String,
    pub target_classification: String,
    pub count: u64,
    pub distinct_records: u64,
}

/// Classification matrix cell.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct ClassificationMatrixCell {
    pub from_class: String,
    pub to_class: String,
    pub count: u64,
}

/// Latency and revision-age statistical distribution summary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct LatencyDistribution {
    pub sample_size: u64,
    pub min_days: f64,
    pub median_days: f64,
    pub mean_days: f64,
    pub p75_days: f64,
    pub p90_days: f64,
    pub p95_days: f64,
    pub max_days: f64,
    pub buckets: Vec<LatencyBucket>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct LatencyBucket {
    pub label: String,
    pub min_days: f64,
    pub max_days: f64,
    pub count: u64,
    pub percentage: f64,
}

/// Revision Batch Candidate representing an unusual burst of modifications.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct RevisionBatchCandidate {
    pub batch_id: Uuid,
    pub window_start: DateTime<Utc>,
    pub window_end: DateTime<Utc>,
    pub event_count: u64,
    pub distinct_records: u64,
    pub dominant_event_type: String,
    pub dominant_category: RevisionCategory,
    pub dominant_classification: Option<String>,
    pub median_revision_age_days: f64,
    pub detection_time_burst: bool,
    pub source_time_burst: bool,
}

/// Geographic revision aggregate for Chicago administrative areas.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct GeographicAggregate {
    pub area_type: String, // "community_area", "district", "ward"
    pub area_id: String,
    pub area_name: Option<String>,
    pub total_records: u64,
    pub revised_records: u64,
    pub revision_events: u64,
    pub revision_rate_per_100_records: f64,
    pub classification_changes: u64,
    pub missing_records: u64,
}

/// Snapshot comparison summary between two observation points.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct SnapshotComparisonSummary {
    pub snapshot_a_id: Uuid,
    pub snapshot_a_date: DateTime<Utc>,
    pub snapshot_b_id: Uuid,
    pub snapshot_b_date: DateTime<Utc>,
    pub records_in_a: u64,
    pub records_in_b: u64,
    pub net_count_difference: i64,
    pub added_in_b: u64,
    pub missing_in_b: u64,
    pub modified_between: u64,
    pub unchanged: u64,
    pub classification_shifts: u64,
    pub gross_events_between: u64,
}

/// Statistical impact analysis cohort cell.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct StatisticalImpactCohortCell {
    pub incident_year: i32,
    pub observation_date: DateTime<Utc>,
    pub baseline_count: u64,
    pub current_observed_count: u64,
    pub net_change: i64,
    pub percentage_change: f64,
    pub substantive_revisions_count: u64,
}
