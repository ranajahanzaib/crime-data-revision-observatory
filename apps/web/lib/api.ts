import {
  ClassificationMatrixCell,
  ClassificationTransition,
  FieldVolatilityMetric,
  GeographicAggregate,
  LatencyDistribution,
  OverviewKpi,
  ReconciliationRun,
  RevisionBatchCandidate,
  RevisionEvent,
  RevisionTimeSeriesPoint,
  SnapshotComparisonSummary,
  SnapshotManifest,
  StatisticalImpactCohortCell,
  SyncRun,
} from "./types";

const API_BASE_URL = process.env.NEXT_PUBLIC_API_URL || "http://localhost:8080";

async function fetchJson<T>(path: string, fallback: T): Promise<T> {
  try {
    const res = await fetch(`${API_BASE_URL}${path}`, {
      next: { revalidate: 0 },
      headers: { Accept: "application/json" },
    });
    if (!res.ok) {
      console.warn(
        `API returned ${res.status} for ${path}, using mock fallback`,
      );
      return fallback;
    }
    return (await res.json()) as T;
  } catch (err) {
    // Backend offline or running in build step
    return fallback;
  }
}

export async function getOverviewKpis(): Promise<OverviewKpi> {
  const fallback: OverviewKpi = {
    current_records: 248,
    baseline_records: 200,
    total_unique_records: 254,
    total_revisions: 142,
    substantively_modified_records: 58,
    total_field_changes: 184,
    record_additions: 48,
    metadata_only_updates: 15,
    missing_candidates: 3,
    confirmed_missing: 6,
    reappeared_records: 2,
    classification_changes: 24,
    geographic_changes: 36,
    avg_revisions_per_modified_record: 2.4,
    modified_record_share: 0.29,
    median_detection_lag_seconds: 142.5,
    median_revision_age_days: 12.4,
    monitoring_coverage_days: 90.0,
    last_sync_at: new Date(Date.now() - 3600000 * 4).toISOString(),
    last_reconciliation_at: new Date(Date.now() - 86400000).toISOString(),
    data_as_of: new Date().toISOString(),
    manifest_generation: 4,
    is_demonstration: true,
  };
  return fetchJson<OverviewKpi>("/api/v1/overview", fallback);
}

export async function getTimeSeries(): Promise<RevisionTimeSeriesPoint[]> {
  const now = Date.now();
  const dayMs = 86400000;
  const fallback: RevisionTimeSeriesPoint[] = [
    {
      bucket: new Date(now - dayMs * 14).toISOString(),
      additions: 200,
      modifications: 0,
      metadata_updates: 0,
      missing_confirmed: 0,
      reappearances: 0,
      total_events: 200,
    },
    {
      bucket: new Date(now - dayMs * 11).toISOString(),
      additions: 18,
      modifications: 12,
      metadata_updates: 4,
      missing_confirmed: 0,
      reappearances: 0,
      total_events: 34,
    },
    {
      bucket: new Date(now - dayMs * 9).toISOString(),
      additions: 12,
      modifications: 15,
      metadata_updates: 2,
      missing_confirmed: 1,
      reappearances: 0,
      total_events: 30,
    },
    {
      bucket: new Date(now - dayMs * 7).toISOString(),
      additions: 8,
      modifications: 24,
      metadata_updates: 5,
      missing_confirmed: 2,
      reappearances: 1,
      total_events: 40,
    },
    {
      bucket: new Date(now - dayMs * 5).toISOString(),
      additions: 5,
      modifications: 32,
      metadata_updates: 3,
      missing_confirmed: 1,
      reappearances: 0,
      total_events: 41,
    },
    {
      bucket: new Date(now - dayMs * 3).toISOString(),
      additions: 3,
      modifications: 14,
      metadata_updates: 1,
      missing_confirmed: 1,
      reappearances: 1,
      total_events: 20,
    },
    {
      bucket: new Date(now - dayMs * 1).toISOString(),
      additions: 2,
      modifications: 8,
      metadata_updates: 0,
      missing_confirmed: 1,
      reappearances: 0,
      total_events: 11,
    },
  ];
  const res = await fetchJson<{ series: RevisionTimeSeriesPoint[] }>(
    "/api/v1/revisions/timeseries",
    { series: fallback },
  );
  return res.series || fallback;
}

export const fallbackRevisions: RevisionEvent[] = [
    {
      event_id: "7b4c6e91-83f1-4e92-a1b2-019283746501",
      dataset_id: "chicago-crimes",
      record_id: "13500124",
      event_type: "RECORD_MODIFIED",
      event_sequence: 3,
      sync_run_id: "4f3b2a10-9988-7766-5544-332211009988",
      previous_version_id: "a1b2c3d4-e5f6-7a8b-9c0d-1e2f3a4b5c6d",
      current_version_id: "b2c3d4e5-f6a7-8b9c-0d1e-2f3a4b5c6d7e",
      previous_payload_hash: "9f8e7d6c5b4a3210fedcba0987654321",
      current_payload_hash: "1234567890abcdef1234567890abcdef",
      source_updated_at_before: new Date(
        Date.now() - 86400000 * 5,
      ).toISOString(),
      source_updated_at_after: new Date(
        Date.now() - 86400000 * 2,
      ).toISOString(),
      detected_at: new Date(Date.now() - 3600000 * 2).toISOString(),
      observed_at: new Date(Date.now() - 3600000 * 2).toISOString(),
      incident_date: new Date(Date.now() - 86400000 * 45).toISOString(),
      changed_field_count: 2,
      revision_categories: ["CLASSIFICATION", "STATUS"],
      schema_version: "v1.0.0",
      confidence_status: "HIGH",
    },
    {
      event_id: "2c3d4e5f-6a7b-8c9d-0e1f-2a3b4c5d6e7f",
      dataset_id: "chicago-crimes",
      record_id: "13500125",
      event_type: "RECORD_MODIFIED",
      event_sequence: 2,
      sync_run_id: "4f3b2a10-9988-7766-5544-332211009988",
      previous_version_id: "c3d4e5f6-a7b8-9c0d-1e2f-3a4b5c6d7e8f",
      current_version_id: "d4e5f6a7-b8c9-0d1e-2f3a-4b5c6d7e8f9a",
      previous_payload_hash: "abcdef0123456789abcdef0123456789",
      current_payload_hash: "fedcba9876543210fedcba9876543210",
      source_updated_at_before: new Date(
        Date.now() - 86400000 * 8,
      ).toISOString(),
      source_updated_at_after: new Date(
        Date.now() - 86400000 * 3,
      ).toISOString(),
      detected_at: new Date(Date.now() - 3600000 * 4).toISOString(),
      observed_at: new Date(Date.now() - 3600000 * 4).toISOString(),
      incident_date: new Date(Date.now() - 86400000 * 30).toISOString(),
      changed_field_count: 1,
      revision_categories: ["GEOGRAPHIC"],
      schema_version: "v1.0.0",
      confidence_status: "HIGH",
    },
    {
      event_id: "3d4e5f6a-7b8c-9d0e-1f2a-3b4c5d6e7f8a",
      dataset_id: "chicago-crimes",
      record_id: "13500126",
      event_type: "METADATA_UPDATED",
      event_sequence: 2,
      sync_run_id: "4f3b2a10-9988-7766-5544-332211009988",
      previous_version_id: "d4e5f6a7-b8c9-0d1e-2f3a-4b5c6d7e8f9b",
      current_version_id: "e5f6a7b8-c9d0-1e2f-3a4b-5c6d7e8f9a0b",
      previous_payload_hash: "11223344556677889900aabbccddeeff",
      current_payload_hash: "11223344556677889900aabbccddeeff",
      source_updated_at_before: new Date(
        Date.now() - 86400000 * 12,
      ).toISOString(),
      source_updated_at_after: new Date(
        Date.now() - 86400000 * 1,
      ).toISOString(),
      detected_at: new Date(Date.now() - 3600000 * 6).toISOString(),
      observed_at: new Date(Date.now() - 3600000 * 6).toISOString(),
      incident_date: new Date(Date.now() - 86400000 * 60).toISOString(),
      changed_field_count: 1,
      revision_categories: ["METADATA"],
      schema_version: "v1.0.0",
      confidence_status: "HIGH",
    },
    {
      event_id: "4e5f6a7b-8c9d-0e1f-2a3b-4c5d6e7f8a9b",
      dataset_id: "chicago-crimes",
      record_id: "13500127",
      event_type: "MISSING_CONFIRMED",
      event_sequence: 3,
      sync_run_id: "5f4b3a20-8877-6655-4433-221100998877",
      previous_version_id: "e5f6a7b8-c9d0-1e2f-3a4b-5c6d7e8f9a0c",
      current_version_id: "f6a7b8c9-d0e1-2f3a-4b5c-6d7e8f9a0b1c",
      previous_payload_hash: "aabbccddeeff00112233445566778899",
      current_payload_hash: "aabbccddeeff00112233445566778899",
      source_updated_at_before: new Date(
        Date.now() - 86400000 * 20,
      ).toISOString(),
      source_updated_at_after: new Date(
        Date.now() - 86400000 * 20,
      ).toISOString(),
      detected_at: new Date(Date.now() - 86400000 * 1).toISOString(),
      observed_at: new Date(Date.now() - 86400000 * 1).toISOString(),
      incident_date: new Date(Date.now() - 86400000 * 90).toISOString(),
      changed_field_count: 0,
      revision_categories: ["STRUCTURAL"],
      schema_version: "v1.0.0",
      confidence_status: "HIGH",
    },
    {
      event_id: "5f6a7b8c-9d0e-1f2a-3b4c-5d6e7f8a9b0c",
      dataset_id: "chicago-crimes",
      record_id: "13500128",
      event_type: "RECORD_REAPPEARED",
      event_sequence: 4,
      sync_run_id: "6f5b4a30-7766-5544-3322-110099887766",
      previous_version_id: "f6a7b8c9-d0e1-2f3a-4b5c-6d7e8f9a0b1d",
      current_version_id: "a7b8c9d0-e1f2-3a4b-5c6d-7e8f9a0b1c2d",
      previous_payload_hash: "00112233445566778899aabbccddeeff",
      current_payload_hash: "00112233445566778899aabbccddeeff",
      source_updated_at_before: new Date(
        Date.now() - 86400000 * 15,
      ).toISOString(),
      source_updated_at_after: new Date(
        Date.now() - 86400000 * 1,
      ).toISOString(),
      detected_at: new Date(Date.now() - 3600000 * 12).toISOString(),
      observed_at: new Date(Date.now() - 3600000 * 12).toISOString(),
      incident_date: new Date(Date.now() - 86400000 * 75).toISOString(),
      changed_field_count: 0,
      revision_categories: ["STRUCTURAL"],
      schema_version: "v1.0.0",
      confidence_status: "HIGH",
    },
  ];

export async function getRevisions(
  limit = 50,
  offset = 0,
): Promise<{ items: RevisionEvent[]; total: number }> {
  const res = await fetchJson<{ items: RevisionEvent[] }>(
    `/api/v1/revisions?limit=${limit}&offset=${offset}`,
    { items: fallbackRevisions },
  );
  return { items: res.items || fallbackRevisions, total: 142 };
}

export async function getFieldVolatility(): Promise<FieldVolatilityMetric[]> {
  const fallback: FieldVolatilityMetric[] = [
    {
      field_name: "primary_type",
      field_type: "string",
      is_substantive: true,
      total_changes: 24,
      distinct_records_affected: 22,
      change_rate_per_record: 1.09,
      null_to_value_transitions: 0,
      value_to_null_transitions: 0,
      first_changed_at: new Date(Date.now() - 86400000 * 30).toISOString(),
      latest_changed_at: new Date().toISOString(),
    },
    {
      field_name: "arrest",
      field_type: "boolean",
      is_substantive: true,
      total_changes: 38,
      distinct_records_affected: 35,
      change_rate_per_record: 1.08,
      null_to_value_transitions: 0,
      value_to_null_transitions: 0,
      first_changed_at: new Date(Date.now() - 86400000 * 40).toISOString(),
      latest_changed_at: new Date().toISOString(),
    },
    {
      field_name: "location_description",
      field_type: "string",
      is_substantive: true,
      total_changes: 32,
      distinct_records_affected: 30,
      change_rate_per_record: 1.06,
      null_to_value_transitions: 8,
      value_to_null_transitions: 2,
      first_changed_at: new Date(Date.now() - 86400000 * 50).toISOString(),
      latest_changed_at: new Date().toISOString(),
    },
    {
      field_name: "ward",
      field_type: "integer",
      is_substantive: true,
      total_changes: 19,
      distinct_records_affected: 19,
      change_rate_per_record: 1.0,
      null_to_value_transitions: 5,
      value_to_null_transitions: 0,
      first_changed_at: new Date(Date.now() - 86400000 * 60).toISOString(),
      latest_changed_at: new Date().toISOString(),
    },
    {
      field_name: "updated_on",
      field_type: "timestamp",
      is_substantive: false,
      total_changes: 142,
      distinct_records_affected: 85,
      change_rate_per_record: 1.67,
      null_to_value_transitions: 0,
      value_to_null_transitions: 0,
      first_changed_at: new Date(Date.now() - 86400000 * 90).toISOString(),
      latest_changed_at: new Date().toISOString(),
    },
  ];
  const res = await fetchJson<{ fields: FieldVolatilityMetric[] }>(
    "/api/v1/fields",
    { fields: fallback },
  );
  return res.fields || fallback;
}

export async function getClassificationTransitions(): Promise<
  ClassificationTransition[]
> {
  const fallback: ClassificationTransition[] = [
    {
      source_classification: "THEFT",
      target_classification: "ROBBERY",
      count: 14,
      distinct_records: 14,
    },
    {
      source_classification: "BATTERY",
      target_classification: "ASSAULT",
      count: 12,
      distinct_records: 12,
    },
    {
      source_classification: "BURGLARY",
      target_classification: "CRIMINAL DAMAGE",
      count: 8,
      distinct_records: 8,
    },
    {
      source_classification: "ASSAULT",
      target_classification: "BATTERY",
      count: 6,
      distinct_records: 6,
    },
    {
      source_classification: "MOTOR VEHICLE THEFT",
      target_classification: "THEFT",
      count: 5,
      distinct_records: 5,
    },
    {
      source_classification: "ROBBERY",
      target_classification: "THEFT",
      count: 4,
      distinct_records: 4,
    },
  ];
  const res = await fetchJson<{ transitions: ClassificationTransition[] }>(
    "/api/v1/classifications/transitions",
    { transitions: fallback },
  );
  return res.transitions || fallback;
}

export async function getClassificationMatrix(): Promise<
  ClassificationMatrixCell[]
> {
  const fallback: ClassificationMatrixCell[] = [
    { from_class: "THEFT", to_class: "ROBBERY", count: 14 },
    { from_class: "THEFT", to_class: "BURGLARY", count: 3 },
    { from_class: "BATTERY", to_class: "ASSAULT", count: 12 },
    { from_class: "BATTERY", to_class: "DOMESTIC BATTERY", count: 9 },
    { from_class: "BURGLARY", to_class: "CRIMINAL DAMAGE", count: 8 },
    { from_class: "ASSAULT", to_class: "BATTERY", count: 6 },
    { from_class: "ROBBERY", to_class: "THEFT", count: 4 },
  ];
  const res = await fetchJson<{ matrix: ClassificationMatrixCell[] }>(
    "/api/v1/classifications/matrix",
    { matrix: fallback },
  );
  return res.matrix || fallback;
}

export async function getLatencyDistribution(): Promise<LatencyDistribution> {
  const fallback: LatencyDistribution = {
    sample_size: 142,
    min_days: 0.1,
    median_days: 12.4,
    mean_days: 28.5,
    p75_days: 34.0,
    p90_days: 82.5,
    p95_days: 145.0,
    max_days: 620.0,
    buckets: [
      {
        label: "< 1 day",
        min_days: 0,
        max_days: 1,
        count: 28,
        percentage: 19.7,
      },
      {
        label: "1 - 7 days",
        min_days: 1,
        max_days: 7,
        count: 46,
        percentage: 32.4,
      },
      {
        label: "7 - 30 days",
        min_days: 7,
        max_days: 30,
        count: 34,
        percentage: 23.9,
      },
      {
        label: "1 - 6 months",
        min_days: 30,
        max_days: 180,
        count: 22,
        percentage: 15.5,
      },
      {
        label: "6 - 12 months",
        min_days: 180,
        max_days: 365,
        count: 8,
        percentage: 5.6,
      },
      {
        label: "> 1 year",
        min_days: 365,
        max_days: 3650,
        count: 4,
        percentage: 2.8,
      },
    ],
  };
  return fetchJson<LatencyDistribution>(
    "/api/v1/latency/distribution",
    fallback,
  );
}

export async function getRevisionBatches(): Promise<RevisionBatchCandidate[]> {
  const now = new Date();
  const fallback: RevisionBatchCandidate[] = [
    {
      batch_id: "batch-01928374-6501-4e92-a1b2-019283746501",
      window_start: new Date(now.getTime() - 86400000 * 5).toISOString(),
      window_end: new Date(
        now.getTime() - 86400000 * 5 + 3600000 * 2,
      ).toISOString(),
      event_count: 32,
      distinct_records: 32,
      dominant_event_type: "RECORD_MODIFIED",
      dominant_category: "CLASSIFICATION",
      dominant_classification: "BATTERY",
      median_revision_age_days: 18.2,
      detection_time_burst: false,
      source_time_burst: true,
    },
    {
      batch_id: "batch-01928374-6502-4e92-a1b2-019283746502",
      window_start: new Date(now.getTime() - 86400000 * 12).toISOString(),
      window_end: new Date(
        now.getTime() - 86400000 * 12 + 3600000,
      ).toISOString(),
      event_count: 24,
      distinct_records: 24,
      dominant_event_type: "RECORD_MODIFIED",
      dominant_category: "STATUS",
      dominant_classification: "THEFT",
      median_revision_age_days: 6.4,
      detection_time_burst: true,
      source_time_burst: false,
    },
  ];
  const res = await fetchJson<{ batches: RevisionBatchCandidate[] }>(
    "/api/v1/revisions/batches",
    { batches: fallback },
  );
  return res.batches || fallback;
}

export async function getGeographicAggregates(): Promise<
  GeographicAggregate[]
> {
  const fallback: GeographicAggregate[] = [
    {
      area_type: "community_area",
      area_id: "08",
      area_name: "Near North Side",
      total_records: 450,
      revised_records: 42,
      revision_events: 68,
      revision_rate_per_100_records: 9.3,
      classification_changes: 14,
      missing_records: 2,
    },
    {
      area_type: "community_area",
      area_id: "32",
      area_name: "Loop",
      total_records: 520,
      revised_records: 58,
      revision_events: 92,
      revision_rate_per_100_records: 11.2,
      classification_changes: 18,
      missing_records: 3,
    },
    {
      area_type: "community_area",
      area_id: "25",
      area_name: "Austin",
      total_records: 610,
      revised_records: 74,
      revision_events: 115,
      revision_rate_per_100_records: 12.1,
      classification_changes: 24,
      missing_records: 5,
    },
    {
      area_type: "community_area",
      area_id: "28",
      area_name: "Near West Side",
      total_records: 380,
      revised_records: 36,
      revision_events: 54,
      revision_rate_per_100_records: 9.5,
      classification_changes: 11,
      missing_records: 1,
    },
    {
      area_type: "community_area",
      area_id: "24",
      area_name: "West Town",
      total_records: 290,
      revised_records: 22,
      revision_events: 33,
      revision_rate_per_100_records: 7.6,
      classification_changes: 7,
      missing_records: 0,
    },
    {
      area_type: "community_area",
      area_id: "06",
      area_name: "Lake View",
      total_records: 310,
      revised_records: 19,
      revision_events: 28,
      revision_rate_per_100_records: 6.1,
      classification_changes: 5,
      missing_records: 1,
    },
    {
      area_type: "community_area",
      area_id: "43",
      area_name: "South Shore",
      total_records: 340,
      revised_records: 39,
      revision_events: 58,
      revision_rate_per_100_records: 11.5,
      classification_changes: 12,
      missing_records: 2,
    },
  ];
  const res = await fetchJson<{ areas: GeographicAggregate[] }>(
    "/api/v1/geography",
    { areas: fallback },
  );
  return res.areas || fallback;
}

export async function getSnapshots(): Promise<SnapshotManifest[]> {
  const now = Date.now();
  const dayMs = 86400000;
  const fallback: SnapshotManifest[] = [
    {
      manifest_id: "manifest-004",
      dataset_id: "chicago-crimes",
      generation: 4,
      observed_at: new Date(now).toISOString(),
      record_count: 248,
      revision_event_count: 142,
      source_coverage_start: new Date(now - dayMs * 180).toISOString(),
      source_coverage_end: new Date(now).toISOString(),
      reconciliation_status: "RECONCILED_FULL",
      storage_footprint_bytes: 489200,
      schema_version: "v1.0.0",
      checksum: "7f8b9a0c1d2e3f4a5b6c7d8e9f0a1b2c",
      published_at: new Date(now).toISOString(),
    },
    {
      manifest_id: "manifest-003",
      dataset_id: "chicago-crimes",
      generation: 3,
      observed_at: new Date(now - dayMs * 3).toISOString(),
      record_count: 242,
      revision_event_count: 128,
      source_coverage_start: new Date(now - dayMs * 180).toISOString(),
      source_coverage_end: new Date(now - dayMs * 3).toISOString(),
      reconciliation_status: "SYNCHRONIZED",
      storage_footprint_bytes: 412500,
      schema_version: "v1.0.0",
      checksum: "6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b",
      published_at: new Date(now - dayMs * 3).toISOString(),
    },
    {
      manifest_id: "manifest-002",
      dataset_id: "chicago-crimes",
      generation: 2,
      observed_at: new Date(now - dayMs * 7).toISOString(),
      record_count: 230,
      revision_event_count: 82,
      source_coverage_start: new Date(now - dayMs * 180).toISOString(),
      source_coverage_end: new Date(now - dayMs * 7).toISOString(),
      reconciliation_status: "SYNCHRONIZED",
      storage_footprint_bytes: 356000,
      schema_version: "v1.0.0",
      checksum: "5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a",
      published_at: new Date(now - dayMs * 7).toISOString(),
    },
    {
      manifest_id: "manifest-001",
      dataset_id: "chicago-crimes",
      generation: 1,
      observed_at: new Date(now - dayMs * 14).toISOString(),
      record_count: 200,
      revision_event_count: 0,
      source_coverage_start: new Date(now - dayMs * 180).toISOString(),
      source_coverage_end: new Date(now - dayMs * 14).toISOString(),
      reconciliation_status: "INITIAL_BASELINE",
      storage_footprint_bytes: 298000,
      schema_version: "v1.0.0",
      checksum: "4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f",
      published_at: new Date(now - dayMs * 14).toISOString(),
    },
  ];
  const res = await fetchJson<{ snapshots: SnapshotManifest[] }>(
    "/api/v1/snapshots",
    { snapshots: fallback },
  );
  return res.snapshots || fallback;
}

export async function getSnapshotComparison(
  snapA?: string,
  snapB?: string,
): Promise<SnapshotComparisonSummary> {
  const now = new Date();
  const fallback: SnapshotComparisonSummary = {
    snapshot_a_id: snapA || "manifest-001",
    snapshot_a_date: new Date(now.getTime() - 86400000 * 14).toISOString(),
    snapshot_b_id: snapB || "manifest-004",
    snapshot_b_date: now.toISOString(),
    records_in_a: 200,
    records_in_b: 248,
    net_count_difference: 48,
    added_in_b: 54,
    missing_in_b: 6,
    modified_between: 58,
    unchanged: 142,
    classification_shifts: 24,
    gross_events_between: 142,
  };
  return fetchJson<SnapshotComparisonSummary>(
    `/api/v1/snapshots/compare?snapshot_a=${snapA || ""}&snapshot_b=${snapB || ""}`,
    fallback,
  );
}

export async function getStatisticalImpact(): Promise<
  StatisticalImpactCohortCell[]
> {
  const now = Date.now();
  const dayMs = 86400000;
  const fallback: StatisticalImpactCohortCell[] = [
    {
      incident_year: 2024,
      observation_date: new Date(now - dayMs * 30).toISOString(),
      baseline_count: 420,
      current_observed_count: 448,
      net_change: 28,
      percentage_change: 6.7,
      substantive_revisions_count: 42,
    },
    {
      incident_year: 2024,
      observation_date: new Date(now - dayMs * 20).toISOString(),
      baseline_count: 420,
      current_observed_count: 456,
      net_change: 36,
      percentage_change: 8.6,
      substantive_revisions_count: 54,
    },
    {
      incident_year: 2024,
      observation_date: new Date(now - dayMs * 10).toISOString(),
      baseline_count: 420,
      current_observed_count: 462,
      net_change: 42,
      percentage_change: 10.0,
      substantive_revisions_count: 65,
    },
    {
      incident_year: 2024,
      observation_date: new Date(now).toISOString(),
      baseline_count: 420,
      current_observed_count: 468,
      net_change: 48,
      percentage_change: 11.4,
      substantive_revisions_count: 72,
    },

    {
      incident_year: 2023,
      observation_date: new Date(now - dayMs * 30).toISOString(),
      baseline_count: 510,
      current_observed_count: 504,
      net_change: -6,
      percentage_change: -1.2,
      substantive_revisions_count: 18,
    },
    {
      incident_year: 2023,
      observation_date: new Date(now - dayMs * 20).toISOString(),
      baseline_count: 510,
      current_observed_count: 502,
      net_change: -8,
      percentage_change: -1.6,
      substantive_revisions_count: 22,
    },
    {
      incident_year: 2023,
      observation_date: new Date(now - dayMs * 10).toISOString(),
      baseline_count: 510,
      current_observed_count: 501,
      net_change: -9,
      percentage_change: -1.8,
      substantive_revisions_count: 25,
    },
    {
      incident_year: 2023,
      observation_date: new Date(now).toISOString(),
      baseline_count: 510,
      current_observed_count: 500,
      net_change: -10,
      percentage_change: -2.0,
      substantive_revisions_count: 28,
    },

    {
      incident_year: 2022,
      observation_date: new Date(now - dayMs * 30).toISOString(),
      baseline_count: 480,
      current_observed_count: 482,
      net_change: 2,
      percentage_change: 0.4,
      substantive_revisions_count: 8,
    },
    {
      incident_year: 2022,
      observation_date: new Date(now - dayMs * 20).toISOString(),
      baseline_count: 480,
      current_observed_count: 482,
      net_change: 2,
      percentage_change: 0.4,
      substantive_revisions_count: 9,
    },
    {
      incident_year: 2022,
      observation_date: new Date(now - dayMs * 10).toISOString(),
      baseline_count: 480,
      current_observed_count: 483,
      net_change: 3,
      percentage_change: 0.6,
      substantive_revisions_count: 11,
    },
    {
      incident_year: 2022,
      observation_date: new Date(now).toISOString(),
      baseline_count: 480,
      current_observed_count: 483,
      net_change: 3,
      percentage_change: 0.6,
      substantive_revisions_count: 12,
    },
  ];
  const res = await fetchJson<{ cells: StatisticalImpactCohortCell[] }>(
    "/api/v1/snapshots/statistical-impact",
    { cells: fallback },
  );
  return res.cells || fallback;
}

export async function getSyncRuns(): Promise<SyncRun[]> {
  const now = Date.now();
  const dayMs = 86400000;
  const fallback: SyncRun[] = [
    {
      run_id: "run-004",
      dataset_id: "chicago-crimes",
      run_type: "INCREMENTAL",
      status: "COMPLETED",
      started_at: new Date(now - 3600000 * 4).toISOString(),
      completed_at: new Date(now - 3600000 * 4 + 45000).toISOString(),
      duration_ms: 45000,
      high_water_mark_before: new Date(now - dayMs * 3).toISOString(),
      high_water_mark_after: new Date(now).toISOString(),
      records_retrieved: 42,
      records_accepted: 42,
      records_rejected: 0,
      records_added: 6,
      records_modified: 14,
      metadata_updates: 4,
      records_unchanged: 18,
      bytes_downloaded: 185000,
      api_requests: 1,
      retry_count: 0,
      error_message: null,
    },
    {
      run_id: "run-003",
      dataset_id: "chicago-crimes",
      run_type: "INCREMENTAL",
      status: "COMPLETED",
      started_at: new Date(now - dayMs * 3).toISOString(),
      completed_at: new Date(now - dayMs * 3 + 52000).toISOString(),
      duration_ms: 52000,
      high_water_mark_before: new Date(now - dayMs * 7).toISOString(),
      high_water_mark_after: new Date(now - dayMs * 3).toISOString(),
      records_retrieved: 58,
      records_accepted: 58,
      records_rejected: 0,
      records_added: 12,
      records_modified: 24,
      metadata_updates: 6,
      records_unchanged: 16,
      bytes_downloaded: 240000,
      api_requests: 1,
      retry_count: 0,
      error_message: null,
    },
    {
      run_id: "run-002",
      dataset_id: "chicago-crimes",
      run_type: "INCREMENTAL",
      status: "COMPLETED",
      started_at: new Date(now - dayMs * 7).toISOString(),
      completed_at: new Date(now - dayMs * 7 + 48000).toISOString(),
      duration_ms: 48000,
      high_water_mark_before: new Date(now - dayMs * 14).toISOString(),
      high_water_mark_after: new Date(now - dayMs * 7).toISOString(),
      records_retrieved: 84,
      records_accepted: 84,
      records_rejected: 0,
      records_added: 30,
      records_modified: 20,
      metadata_updates: 5,
      records_unchanged: 29,
      bytes_downloaded: 380000,
      api_requests: 1,
      retry_count: 0,
      error_message: null,
    },
    {
      run_id: "run-001",
      dataset_id: "chicago-crimes",
      run_type: "BOOTSTRAP",
      status: "COMPLETED",
      started_at: new Date(now - dayMs * 14).toISOString(),
      completed_at: new Date(now - dayMs * 14 + 120000).toISOString(),
      duration_ms: 120000,
      high_water_mark_before: null,
      high_water_mark_after: new Date(now - dayMs * 14).toISOString(),
      records_retrieved: 200,
      records_accepted: 200,
      records_rejected: 0,
      records_added: 200,
      records_modified: 0,
      metadata_updates: 0,
      records_unchanged: 0,
      bytes_downloaded: 890000,
      api_requests: 1,
      retry_count: 0,
      error_message: null,
    },
  ];
  const res = await fetchJson<{ runs: SyncRun[] }>("/api/v1/sync-runs", {
    runs: fallback,
  });
  return res.runs || fallback;
}

export async function getReconciliationRuns(): Promise<ReconciliationRun[]> {
  const now = Date.now();
  const dayMs = 86400000;
  const fallback: ReconciliationRun[] = [
    {
      run_id: "rec-002",
      dataset_id: "chicago-crimes",
      scope: "FULL",
      partition_key: null,
      status: "COMPLETED",
      started_at: new Date(now - 86400000).toISOString(),
      completed_at: new Date(now - 86400000 + 64000).toISOString(),
      records_examined: 248,
      missing_candidates_detected: 3,
      missing_confirmed_detected: 6,
      reappeared_records_detected: 2,
      silent_modifications_detected: 4,
      coverage_ratio: 1.0,
      error_message: null,
    },
    {
      run_id: "rec-001",
      dataset_id: "chicago-crimes",
      scope: "IDENTITIES",
      partition_key: null,
      status: "COMPLETED",
      started_at: new Date(now - dayMs * 8).toISOString(),
      completed_at: new Date(now - dayMs * 8 + 32000).toISOString(),
      records_examined: 220,
      missing_candidates_detected: 2,
      missing_confirmed_detected: 0,
      reappeared_records_detected: 0,
      silent_modifications_detected: 0,
      coverage_ratio: 1.0,
      error_message: null,
    },
  ];
  const res = await fetchJson<{ runs: ReconciliationRun[] }>(
    "/api/v1/reconciliations",
    { runs: fallback },
  );
  return res.runs || fallback;
}

export async function triggerSeedDemo(): Promise<{ status: string }> {
  try {
    const res = await fetch(`${API_BASE_URL}/api/v1/demo/seed`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
    });
    return await res.json();
  } catch (err) {
    return { status: "DEMO_SEEDED_LOCAL" };
  }
}
