# Architecture & System Design

The **Crime Data Revision Observatory** is an enterprise-grade data intelligence platform built to monitor, preserve, analyze, and visualize mutations and evolution within government public safety records over time.

## Architectural Overview

```
                      +------------------------------------------+
                      |       City of Chicago Socrata API        |
                      |          (Dataset ID: ijzp-q8t2)         |
                      +--------------------+---------------------+
                                           |
                                    HTTPS / JSON
                                           v
+---------------------------------------------------------------------------------+
|                                Observatory Core                                 |
|                                                                                 |
|  +--------------------+    +-----------------------+    +--------------------+  |
|  |   Source Socrata   | -> |     Normalization     | -> |  Revision Engine   |  |
|  | (Keyset Streaming) |    |  (BLAKE3 Hashes/Diff) |    |  (State Transition)|  |
|  +--------------------+    +-----------------------+    +--------------------+  |
|                                                                    |            |
|               +--------------------+-------------------------------+            |
|               |                    |                                            |
|               v                    v                                            |
|     +--------------------+  +--------------------+   +-----------------------+  |
|     |  Parquet Storage   |  |   Metadata Store   |   |    Reconciliation     |  |
|     |  (ZSTD Compressed  |  |  (SQLite Registry  |   |  (Missing Detection,  |  |
|     |   Time/Type Part.) |  |   Sync Runs, Audit)|   |   State Reversal)     |  |
|     +---------+----------+  +----------+---------+   +-----------------------+  |
|               |                        |                                        |
|               +-----------+------------+                                        |
|                           v                                                     |
|                 +--------------------+                                          |
|                 |   DuckDB Engine    |                                          |
|                 | (Temporal OLAP,    |                                          |
|                 |  Cohort & Drift)   |                                          |
|                 +---------+----------+                                          |
|                           |                                                     |
|                           v                                                     |
|                 +--------------------+                                          |
|                 |     Axum REST      |                                          |
|                 | (OpenAPI / Swagger)|                                          |
|                 +---------+----------+                                          |
+---------------------------+-----------------------------------------------------+
                            |
                     HTTP / JSON REST
                            v
+---------------------------------------------------------------------------------+
|                       Observatory Web Frontend (Next.js)                        |
|                                                                                 |
|  - Enterprise Dark Navy Theme (#0F1018)       - Side-by-Side Diff Drawer        |
|  - D3.js Revision & Sankey Visualizations     - Point-in-Time Snapshot Compare  |
|  - TanStack Virtual/Table & Query             - Epistemological Limitations     |
+---------------------------------------------------------------------------------+
```

## Key Architectural Principles

1. **Pure Domain & Zero-Side-Effect Engine**: The revision state machine (`crates/revision-engine`) has zero I/O dependencies. It takes previous states and current observations, returning deterministic mutation events and diff records.
2. **Dual-Hash Integrity (BLAKE3)**:
   - `payload_hash`: Computed solely across substantive business fields (IUCR, classification, coordinates, arrest, domestic). Ignores modification metadata touches.
   - `full_hash`: Computed across all fields, including `source_updated_at`.
3. **Partitioned Immutable Ledger**:
   - Historical revisions and records are appended to compressed Apache Parquet tables partitioned by observation year and month.
   - Atomic staging directory swap ensures no partial writes corrupt query readers.
4. **Embedded In-Process Analytics**:
   - DuckDB enables real-time OLAP aggregations, cohort survival matrices, and classification drift queries directly over Parquet files on NVMe storage without external database overhead.
