# Crime Data Revision Observatory

[![CI](https://github.com/ranajahanzaib/crime-data-revision-observatory/actions/workflows/ci.yml/badge.svg)](https://github.com/ranajahanzaib/crime-data-revision-observatory/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.85%2B-orange.svg)](https://www.rust-lang.org/)
[![Next.js](https://img.shields.io/badge/Next.js-16-black.svg)](https://nextjs.org/)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen.svg)](./CONTRIBUTING.md)

> **Observe how public records evolve.**
>
> An open-source data intelligence, historical versioning, temporal analytics, and government data transparency platform monitoring the evolution of official City of Chicago public safety records over time.

---

## Visual Preview

| Overview Dashboard                                                 | Revision Explorer                                                  |
| ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| ![Overview Dashboard](./docs/screenshots/1440x900/01_overview.png) | ![Revision Explorer](./docs/screenshots/1440x900/02_revisions.png) |

| Classification Drift (D3 Sankey)                                  | Snapshot Comparison (Waterfall)                                    |
| ----------------------------------------------------------------- | ------------------------------------------------------------------ |
| ![Classification Drift](./docs/screenshots/1440x900/03_drift.png) | ![Snapshot Comparison](./docs/screenshots/1440x900/04_compare.png) |

---

## Mission

Government datasets are frequently treated as static, objective snapshots. In reality, public records are living administrative artifacts: classifications are revised retroactively, incident details are modified months or years later, and records occasionally disappear from open data portals without notice or changelog.

The **Crime Data Revision Observatory** shifts the analytical focus from simple crime frequencies to the **evolution of the dataset itself**:

- **Which records were added after initial publication?**
- **Which records were modified, and how significantly?**
- **Which crime classifications changed (e.g. Theft reclassified to Burglary or Assault)?**
- **Which records disappeared from the public portal, and did any reappear?**
- **How old are incidents when their records are revised?**
- **Do revisions occur individually through detective work, or in large administrative batch bursts?**
- **What did the historical dataset look like at a specific date in the past?**

---

## Architecture

Built for single-machine efficiency with zero distributed operational dependencies:

- **Data Ingestion & Normalization**: High-performance Rust workspace with BLAKE3 cryptographic fingerprinting and keyset streaming over Socrata API (`ijzp-q8t2`).
- **Revision State Machine**: Zero-side-effect deterministic mutation classification (`PRESENT` $\to$ `MISSING_CANDIDATE` $\to$ `MISSING_CONFIRMED` $\to$ `REAPPEARED`).
- **Historical Storage**: Columnar Apache Parquet with Zstandard compression partitioned by year and month.
- **Embedded OLAP**: DuckDB in-process engine providing sub-50ms analytical queries over millions of parquet records.
- **Operational Registry**: Embedded SQLite metadata store tracking generational manifests, sync checkpoints, and data quality alerts.
- **Backend API**: Axum REST server with OpenAPI 3.0 documentation (`/swagger-ui`).
- **Frontend Observatory**: Next.js (App Router), React 19, TypeScript, Tailwind CSS, TanStack Query/Table/Virtual, and custom D3.js temporal visualizations.

---

## Quickstart

### Option 1: Docker Compose (Recommended)

```bash
# Clone the repository
git clone https://github.com/ranajahanzaib/crime-data-revision-observatory.git
cd crime-data-revision-observatory

# Copy environment configuration
cp .env.example .env

# Build and start all services
docker compose up -d --build

# Open the Observatory Web UI:
#   http://localhost:3000
# OpenAPI Swagger Documentation:
#   http://localhost:8080/swagger-ui
```

### Option 2: Local Development with Makefile

```bash
# Install dependencies
make setup

# Seed demonstration data with realistic historical mutations
make demo

# Start backend API (8080) and frontend (3000)
make dev
```

---

## CLI Reference (`observatory`)

The `observatory` binary provides complete command-line control over data operations:

```bash
# Seed 1,000 synthetic records with realistic historical revisions
observatory demo seed --count 1000

# Run live baseline bootstrap from City of Chicago open data
observatory bootstrap --batch-size 5000

# Run incremental synchronization check
observatory sync

# Run reconciliation audit to detect missing or reappeared records
observatory reconcile --scope full

# List point-in-time snapshot manifests
observatory snapshot list

# Compare two historical snapshot generations
observatory snapshot compare --snapshot-a <UUID_A> --snapshot-b <UUID_B>

# Verify cryptographic BLAKE3 integrity of stored Parquet files
observatory verify --dataset chicago-crimes

# Launch REST API server
observatory serve --host 0.0.0.0 --port 8080
```

---

## Epistemological & Methodological Limitations

The Crime Data Revision Observatory is a **data intelligence and record transparency instrument**. It does not measure true criminal incidents in society; it measures the institutional capture, classification, and revision of public records over time.

1. **Seven Distinct Temporal Markers**: The platform strictly differentiates incident occurrence, source modification, ingestion time, first observation, last observation, revision detection, and reconciliation confirmation.
2. **Baseline vs. Subsequent Additions**: Historical tracking begins when the Observatory initializes. Initial baseline records represent an established snapshot, _never_ newly occurring crimes.
3. **Substantive vs. Metadata Mutations**: Revisions are split into substantive business field modifications versus timestamp-only metadata touches (`METADATA_UPDATED`).
4. **Disappearance vs. Official Expungement**: An observed record disappearance indicates omission from the published dataset; it is _not_ legal proof of an expungement or official deletion.
5. **No Individual Surveillance**: The platform strictly avoids individual tracking or exact street-level pinpointing; all spatial analytics aggregate to administrative areas (Community Areas and Police Districts).

---

## Documentation

- [System Architecture](./docs/architecture.md)
- [Methodological & Epistemological Boundaries](./docs/limitations.md)
- [Revision Ledger & State Machine](./docs/revision-ledger.md)
- [Ingestion & Keyset Synchronization](./docs/synchronization.md)
- [Reconciliation Protocol](./docs/reconciliation.md)
- [Snapshot Semantics & Point-in-Time Reconstruction](./docs/snapshot-semantics.md)
- [Analytics Methodology & Metrics](./docs/analytics-methodology.md)
- [Data Quality & Anomaly Detection](./docs/data-quality.md)
- [REST API Reference](./docs/api.md)
- [Data Sources & Socrata API](./docs/data-sources.md)
- [Data Model & Parquet Storage](./docs/data-model.md)
- [Frontend Design & Visualizations](./docs/frontend-design.md)
- [Privacy & Ethical Safeguards](./docs/privacy-and-retention.md)
- [Deployment Guide](./docs/deployment.md)
- [Backup & Disaster Recovery](./docs/backup-and-recovery.md)
- [Performance Benchmarks](./docs/benchmarks.md)

---

## Community & Contributing

- [Contributing Guidelines](./CONTRIBUTING.md)
- [Code of Conduct](./CODE_OF_CONDUCT.md)
- [Security Policy](./SECURITY.md)
- [Changelog](./CHANGELOG.md)

---

## License & Custom Work

[![Hire me](https://img.shields.io/badge/Open%20to%20work-work%40withrana.com-brightgreen)](mailto:work@withrana.com) [![LinkedIn](https://img.shields.io/badge/LinkedIn-workwithrana-0A66C2?style=flat&logo=linkedin&logoColor=white)](https://www.linkedin.com/in/workwithrana)
[![Upwork](https://img.shields.io/badge/Upwork-Hire%20Me-14A800?style=flat&logo=upwork&logoColor=white)](https://www.upwork.com/freelancers/~01bbcf6edb91a8df5f)
[![Contra](https://img.shields.io/badge/Contra-Hire%20Me-000000?style=flat)](https://contra.com/ranajahanzaib/)

**License:** MIT, see [LICENSE](LICENSE). Free for personal, academic, and commercial use.

**Author:** Rana Jahanzaib

**Need this built for your stack?** Email me what you’re working on: work@withrana.com
