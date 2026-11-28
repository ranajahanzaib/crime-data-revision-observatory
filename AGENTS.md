# AGENTS.md

Repository conventions and architectural guidelines for contributors and autonomous systems operating within the Crime Data Revision Observatory codebase.

## Repository Overview

- **crates/domain**: Core domain types, normalized models, events, diff definitions, and error types. Zero I/O dependencies.
- **crates/normalization**: Canonical normalization, coordinate bounds validation, and BLAKE3 payload and full fingerprinting.
- **crates/revision-engine**: Pure state machine evaluating transitions between observed versions and producing revision events and field diffs.
- **crates/source-socrata**: Socrata HTTP client with composite keyset pagination (`updated_on ASC, id ASC`) and `SyntheticSimulator` generating 4 deterministic evolution rounds.
- **crates/parquet-storage**: Arrow schemas, ZSTD Parquet reader/writer, and atomic staging directory publisher.
- **crates/metadata-store**: SQLite metadata and audit store for sync runs, checkpoints, manifests, and data quality incidents.
- **crates/reconciliation**: Auditing coordinator detecting missing record candidates, confirmed missing records, and reappearances.
- **crates/ingestion**: Pipeline coordinator for bootstrap and incremental synchronization.
- **crates/analytics**: In-process DuckDB engine querying Parquet ledger for KPIs, field volatility, drift, batches, and cohorts.
- **crates/scheduler**: Async background scheduler with periodic sync and reconciliation loops.
- **crates/api**: Axum HTTP server with OpenAPI documentation.
- **crates/cli**: `observatory` binary entry point.
- **apps/web**: Next.js 16 (App Router), React 19, TypeScript, Tailwind CSS, TanStack Query/Table/Virtual, and D3.js visualizations.

## Build and Test Commands

- Run all Rust tests: `cargo test --workspace`
- Run integration tests: `cargo test -p observatory-cli --test integration_tests`
- Run benchmarks: `cargo bench -p observatory-cli`
- Run frontend tests: `cd apps/web && pnpm test`
- Build frontend: `cd apps/web && pnpm build`

## Core Architectural Invariants

1. **Seven Timestamps**: The platform strictly separates `occurred_at`, `source_updated_at`, `ingested_at`, `first_observed_at`, `last_observed_at`, `detected_at`, and `confirmed_at`.
2. **Dual BLAKE3 Hashes**: `source_updated_at` and observation metadata must never be included in `payload_hash`. Substantive diffs represent true business field mutations.
3. **Verified Pipelines**: All demonstration data passes through real normalization, revision state evaluation, Parquet columnar storage, SQLite metadata, and DuckDB analytics.
4. **Privacy First**: The platform does not display exact incident address points or individual victim surveillance. Aggregations map only to administrative units (77 Community Areas, 22 Police Districts).
