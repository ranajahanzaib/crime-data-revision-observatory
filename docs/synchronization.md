# Ingestion & Synchronization Engine

The Ingestion Engine connects to the City of Chicago open data portal (Socrata endpoint `ijzp-q8t2.json`) or synthetic simulation streams to ingest and process records with zero data loss.

## Synchronization Protocol

### 1. Keyset Pagination

To avoid Socrata offset limit degradation (`$offset > 50,000`), the engine queries with stable composite ordering:

```sql
SELECT *
FROM ijzp-q8t2
WHERE updated_on > :checkpoint_timestamp
   OR (updated_on = :checkpoint_timestamp AND id > :checkpoint_id)
ORDER BY updated_on ASC, id ASC
LIMIT 5000;
```

### 2. Overlapping Lookback Window

Due to asynchronous replication or network delays across police department source databases, records can occasionally arrive with slightly older `updated_on` timestamps. The Observatory maintains a configurable lookback window (default: 48 hours) to verify recent records and detect delayed revisions.

### 3. Normalization Pipeline

Raw JSON records pass through the canonical normalization pipeline (`crates/normalization`):

1. **Identifier validation**: Numeric ID check and string casing.
2. **IUCR padding**: Standardized to 4 digits with leading zeros (e.g., `"460"` becomes `"0460"`).
3. **Temporal parsing**: Timestamps normalized to ISO-8601 UTC.
4. **Coordinate validation**: Latitude bounded within [41.6, 42.1], Longitude bounded within [-87.95, -87.5].
5. **Fingerprint generation**:
   - `payload_hash = blake3(canonical_payload_json)`
   - `full_hash = blake3(canonical_full_record_json)`
