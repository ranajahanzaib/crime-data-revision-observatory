# Snapshot Semantics & Point-in-Time Reconstruction

The Crime Data Revision Observatory enables exact historical reconstruction of the crime record state as observed on any specific observation date or generation.

## Snapshot Model

Every synchronization or reconciliation batch produces a generational manifest (`SnapshotManifest`):

```json
{
  "generation": 42,
  "snapshot_id": "018f67e0-9b48-73b0-a889-13e09849202a",
  "dataset_id": "chicago-crimes",
  "observed_at": "2026-11-28T14:30:00Z",
  "record_count": 8241029,
  "fingerprint": "8d3e91a0c7...",
  "partition_files": [
    "records/year=2024/month=11/part-0001.parquet",
    "records/year=2024/month=11/part-0002.parquet"
  ]
}
```

## Point-in-Time Querying

By combining DuckDB's native Parquet filtering with snapshot manifest boundary constraints:

```sql
SELECT
    primary_type,
    count(*) AS incident_count,
    sum(CAST(arrest AS INT)) AS arrest_count
FROM read_parquet('data/records/**/*.parquet')
WHERE valid_from <= '2026-06-01T00:00:00Z'
  AND (valid_to IS NULL OR valid_to > '2026-06-01T00:00:00Z')
GROUP BY primary_type;
```

This reconstructs the exact official record state as it existed on June 1, 2026, regardless of any post-dated revisions introduced subsequently.
