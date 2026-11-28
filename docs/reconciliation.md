# Reconciliation Protocol

The Reconciliation Coordinator (`crates/reconciliation`) performs periodic audits of current dataset state against source records to detect records that silently disappear, re-appear, or exhibit out-of-band state changes.

## Reconciliation Workflow

```
1. Fetch latest source identifier set or range slice
2. Stream current active records from Parquet snapshot
3. Compare IDs and BLAKE3 payload fingerprints:
   - Present in source & present in local:
     - Fingerprints match -> RECORD_UNCHANGED
     - Fingerprints differ -> Schedule incremental re-ingest
   - Present in local & absent in source:
     - Missing run count = 1 -> Flag as MISSING_CANDIDATE
     - Missing run count >= 2 -> Elevate to MISSING_CONFIRMED
   - Present in source & flagged missing in local:
     - Mark as RECORD_REAPPEARED
4. Record Data Quality Incidents if missing threshold is breached
5. Store reconciliation run manifest in SQLite metadata store
```

## Anomaly Alerts

Reconciliation generates structured `DataQualityIncident` events:

- High-volume missing record spikes (>1% in a single day)
- Rapid state oscillation (record revised >3 times within 7 days)
- Classification reversals (A -> B -> A)
