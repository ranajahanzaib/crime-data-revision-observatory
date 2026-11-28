# REST API Reference

The Observatory backend exposes a high-performance REST API built with Axum, documented via OpenAPI 3.0 and interactive Swagger UI at `/swagger-ui`.

## Base URL

`http://localhost:8080/api/v1`

## Primary Endpoints

| Method | Path                                   | Description                                             |
| ------ | -------------------------------------- | ------------------------------------------------------- |
| `GET`  | `/health`                              | Healthcheck and storage status                          |
| `GET`  | `/api/v1/metrics/overview`             | Core observability KPIs and revision totals             |
| `GET`  | `/api/v1/metrics/activity`             | Daily and hourly revision time-series                   |
| `GET`  | `/api/v1/metrics/field-volatility`     | Volatility ranking per record field                     |
| `GET`  | `/api/v1/metrics/classification-drift` | Source-to-target classification matrix and Sankey flows |
| `GET`  | `/api/v1/metrics/latency-distribution` | Latency histogram and percentiles                       |
| `GET`  | `/api/v1/metrics/batches`              | Identified revision bursts and clustered batch events   |
| `GET`  | `/api/v1/metrics/cohort-matrix`        | Cohort revision survival analysis                       |
| `GET`  | `/api/v1/revisions`                    | Paginated revision ledger with field diffs              |
| `GET`  | `/api/v1/revisions/{id}`               | Revision detail with full previous/current state        |
| `GET`  | `/api/v1/records/{id}`                 | Complete lifecycle history of a specific crime record   |
| `GET`  | `/api/v1/snapshots`                    | List generation manifests and point-in-time snapshots   |
| `GET`  | `/api/v1/snapshots/compare`            | Compare two snapshots with waterfall metrics            |
| `GET`  | `/api/v1/reconciliation/runs`          | List reconciliation audit history                       |
| `GET`  | `/api/v1/reconciliation/missing`       | Paginated missing candidate and confirmed records       |
| `GET`  | `/api/v1/data-quality/incidents`       | Detected data quality alerts and anomalies              |
| `GET`  | `/api/v1/sync/runs`                    | Ingestion sync runs and checkpoint status               |
| `GET`  | `/api/v1/export/records`               | Stream Parquet or NDJSON record export                  |
| `GET`  | `/api/v1/export/revisions`             | Stream Parquet or NDJSON revision export                |
