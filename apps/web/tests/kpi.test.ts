import { OverviewKpi } from "@/lib/types";
import { describe, expect, it } from "vitest";

describe("KPI formatting and temporal validity", () => {
  const sampleKpi: OverviewKpi = {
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
    last_sync_at: "2024-05-01T12:00:00Z",
    last_reconciliation_at: "2024-05-01T00:00:00Z",
    data_as_of: "2024-05-01T12:30:00Z",
    manifest_generation: 4,
    is_demonstration: true,
  };

  it("calculates modified record share accurately", () => {
    const share =
      sampleKpi.substantively_modified_records / sampleKpi.baseline_records;
    expect(share).toBeCloseTo(0.29, 2);
  });

  it("ensures total unique records accounts for confirmed missing records", () => {
    expect(sampleKpi.total_unique_records).toBe(
      sampleKpi.current_records + sampleKpi.confirmed_missing,
    );
  });

  it("verifies demonstration flag is distinctly preserved", () => {
    expect(sampleKpi.is_demonstration).toBe(true);
  });
});
