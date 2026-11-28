export type RevisionEventType =
  | "BASELINE_OBSERVED"
  | "RECORD_ADDED"
  | "RECORD_MODIFIED"
  | "METADATA_UPDATED"
  | "MISSING_CANDIDATE"
  | "MISSING_CONFIRMED"
  | "RECORD_REAPPEARED";

export type RevisionCategory =
  | "CLASSIFICATION"
  | "GEOGRAPHIC"
  | "STATUS"
  | "TEMPORAL"
  | "METADATA"
  | "STRUCTURAL";

export type ChangeType = "MODIFIED" | "ADDED" | "REMOVED";

export interface FieldDifference {
  event_id: string;
  record_id: string;
  field_name: string;
  field_type: string;
  old_value: string | null;
  new_value: string | null;
  change_type: ChangeType;
  observed_at: string;
}

export interface RevisionEvent {
  event_id: string;
  dataset_id: string;
  record_id: string;
  event_type: RevisionEventType;
  event_sequence: number;
  sync_run_id: string;
  previous_version_id: string | null;
  current_version_id: string;
  previous_payload_hash: string | null;
  current_payload_hash: string;
  source_updated_at_before: string | null;
  source_updated_at_after: string;
  detected_at: string;
  observed_at: string;
  incident_date: string | null;
  changed_field_count: number;
  revision_categories: RevisionCategory[];
  schema_version: string;
  confidence_status: "HIGH" | "PROVISIONAL" | "UNCERTAIN";
}

export interface NormalizedCrimeRecord {
  id: string;
  case_number: string | null;
  incident_date: string;
  block: string;
  iucr: string;
  primary_type: string;
  description: string;
  location_description: string | null;
  arrest: boolean;
  domestic: boolean;
  beat: string | null;
  district: string | null;
  ward: number | null;
  community_area: number | null;
  fbi_code: string | null;
  x_coordinate: number | null;
  y_coordinate: number | null;
  incident_year: number;
  source_updated_at: string;
  latitude: number | null;
  longitude: number | null;
}

export interface ObservedRecordVersion {
  record_id: string;
  version_id: string;
  version_sequence: number;
  payload_hash: string;
  full_hash: string;
  first_observed_at: string;
  last_observed_at: string;
  observed_valid_from: string;
  observed_valid_to: string | null;
  source_updated_at: string;
  presence_status:
    | "PRESENT"
    | "MISSING_CANDIDATE"
    | "MISSING_CONFIRMED"
    | "REAPPEARED";
  sync_run_id: string;
  schema_version: string;
  normalized_payload: NormalizedCrimeRecord;
}

export interface OverviewKpi {
  current_records: number;
  baseline_records: number;
  total_unique_records: number;
  total_revisions: number;
  substantively_modified_records: number;
  total_field_changes: number;
  record_additions: number;
  metadata_only_updates: number;
  missing_candidates: number;
  confirmed_missing: number;
  reappeared_records: number;
  classification_changes: number;
  geographic_changes: number;
  avg_revisions_per_modified_record: number;
  modified_record_share: number;
  median_detection_lag_seconds: number;
  median_revision_age_days: number;
  monitoring_coverage_days: number;
  last_sync_at: string | null;
  last_reconciliation_at: string | null;
  data_as_of: string;
  manifest_generation: number;
  is_demonstration: boolean;
}

export interface RevisionTimeSeriesPoint {
  bucket: string;
  additions: number;
  modifications: number;
  metadata_updates: number;
  missing_confirmed: number;
  reappearances: number;
  total_events: number;
}

export interface FieldVolatilityMetric {
  field_name: string;
  field_type: string;
  is_substantive: boolean;
  total_changes: number;
  distinct_records_affected: number;
  change_rate_per_record: number;
  null_to_value_transitions: number;
  value_to_null_transitions: number;
  first_changed_at: string | null;
  latest_changed_at: string | null;
}

export interface ClassificationTransition {
  source_classification: string;
  target_classification: string;
  count: number;
  distinct_records: number;
}

export interface ClassificationMatrixCell {
  from_class: string;
  to_class: string;
  count: number;
}

export interface LatencyBucket {
  label: string;
  min_days: number;
  max_days: number;
  count: number;
  percentage: number;
}

export interface LatencyDistribution {
  sample_size: number;
  min_days: number;
  median_days: number;
  mean_days: number;
  p75_days: number;
  p90_days: number;
  p95_days: number;
  max_days: number;
  buckets: LatencyBucket[];
}

export interface RevisionBatchCandidate {
  batch_id: string;
  window_start: string;
  window_end: string;
  event_count: number;
  distinct_records: number;
  dominant_event_type: string;
  dominant_category: RevisionCategory;
  dominant_classification: string | null;
  median_revision_age_days: number;
  detection_time_burst: boolean;
  source_time_burst: boolean;
}

export interface GeographicAggregate {
  area_type: string;
  area_id: string;
  area_name: string | null;
  total_records: number;
  revised_records: number;
  revision_events: number;
  revision_rate_per_100_records: number;
  classification_changes: number;
  missing_records: number;
}

export interface SnapshotManifest {
  manifest_id: string;
  dataset_id: string;
  generation: number;
  observed_at: string;
  record_count: number;
  revision_event_count: number;
  source_coverage_start: string | null;
  source_coverage_end: string | null;
  reconciliation_status: string;
  storage_footprint_bytes: number;
  schema_version: string;
  checksum: string;
  published_at: string;
}

export interface SnapshotComparisonSummary {
  snapshot_a_id: string;
  snapshot_a_date: string;
  snapshot_b_id: string;
  snapshot_b_date: string;
  records_in_a: number;
  records_in_b: number;
  net_count_difference: number;
  added_in_b: number;
  missing_in_b: number;
  modified_between: number;
  unchanged: number;
  classification_shifts: number;
  gross_events_between: number;
}

export interface StatisticalImpactCohortCell {
  incident_year: number;
  observation_date: string;
  baseline_count: number;
  current_observed_count: number;
  net_change: number;
  percentage_change: number;
  substantive_revisions_count: number;
}

export interface SyncRun {
  run_id: string;
  dataset_id: string;
  run_type: "BOOTSTRAP" | "INCREMENTAL" | "RECONCILIATION" | "DEMO_SIMULATION";
  status:
    | "QUEUED"
    | "RUNNING"
    | "COMPLETED"
    | "COMPLETED_WITH_WARNINGS"
    | "FAILED"
    | "INTERRUPTED";
  started_at: string;
  completed_at: string | null;
  duration_ms: number | null;
  high_water_mark_before: string | null;
  high_water_mark_after: string | null;
  records_retrieved: number;
  records_accepted: number;
  records_rejected: number;
  records_added: number;
  records_modified: number;
  metadata_updates: number;
  records_unchanged: number;
  bytes_downloaded: number;
  api_requests: number;
  retry_count: number;
  error_message: string | null;
}

export interface ReconciliationRun {
  run_id: string;
  dataset_id: string;
  scope: "FULL" | "IDENTITIES" | "CONTENT" | "PARTITION";
  partition_key: string | null;
  status:
    | "QUEUED"
    | "RUNNING"
    | "COMPLETED"
    | "COMPLETED_WITH_WARNINGS"
    | "FAILED"
    | "INTERRUPTED";
  started_at: string;
  completed_at: string | null;
  records_examined: number;
  missing_candidates_detected: number;
  missing_confirmed_detected: number;
  reappeared_records_detected: number;
  silent_modifications_detected: number;
  coverage_ratio: number;
  error_message: string | null;
}
