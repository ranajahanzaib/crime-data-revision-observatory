# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-11-28

### Added

- **Data Ingestion**: High-throughput Socrata client (`ijzp-q8t2`) with composite keyset pagination (`updated_on ASC, id ASC`) and lookback window.
- **Normalization & Cryptographic Fingerprinting**: Canonical data types, IUCR padding, Cook County coordinate bounds, and dual BLAKE3 hashes (`payload_hash` vs `full_hash`).
- **Revision Engine**: Pure state machine detecting additions, substantive modifications, metadata touches, missing candidates, confirmed absences, and reappearances.
- **Columnar Storage & Staging**: Zstandard-compressed Apache Parquet tables with atomic staging publication and snapshot manifests.
- **Metadata Registry**: Embedded SQLite metadata store for synchronization checkpoints, runs, and data quality incident logs.
- **Analytical OLAP Engine**: Embedded DuckDB engine evaluating real-time KPIs, field volatility indices, classification drift, revision latency, and cohort matrices.
- **REST API**: Axum server exposing 30+ endpoints with OpenAPI 3.0 documentation and interactive Swagger UI (`/swagger-ui`).
- **Frontend Dashboard**: Next.js 16 (App Router), React 19, TypeScript, Tailwind CSS, TanStack Query/Table/Virtual, and D3.js visualizations.
- **CLI Binary**: `observatory` executable with 14 subcommands for demonstration seeding, live synchronization, reconciliation, snapshot inspection, and statistics.
- **Deployment**: Multi-stage Dockerfile, Docker Compose stack, Makefile, and automated GitHub Actions CI pipeline.
