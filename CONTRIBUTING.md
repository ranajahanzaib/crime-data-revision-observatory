# Contributing to Crime Data Revision Observatory

Thank you for your interest in contributing to the **Crime Data Revision Observatory**! This project is an open-source data intelligence and transparency initiative observing how public safety records evolve over time.

---

## Code of Conduct

All contributors and participants are expected to adhere to our [Code of Conduct](./CODE_OF_CONDUCT.md).

---

## Development Setup

### Prerequisites

- **Rust**: 1.85+ (`rustup default stable`)
- **Node.js**: 22+ (`node --version`)
- **pnpm**: 12+ (`corepack enable && corepack prepare pnpm@12.3.4 --activate`)
- **Docker** & **Docker Compose** (optional, for containerized local testing)

### Quick Start

```bash
# 1. Clone the repository
git clone https://github.com/ranajahanzaib/crime-data-revision-observatory.git
cd crime-data-revision-observatory

# 2. Setup Rust dependencies and Web packages
make setup

# 3. Seed demonstration data
make demo

# 4. Start local development environment
make dev
```

The REST API will start on `http://localhost:8080`, and the Next.js web interface will be available at `http://localhost:3000`.

---

## Running Tests & Quality Checks

Before submitting a pull request, verify that all tests, linters, and builds pass:

```bash
# Run all Rust unit and integration tests
make test

# Run Rust Clippy and Frontend ESLint
make lint

# Check code formatting
make format

# Run performance benchmarks
make benchmark

# Validate production release builds
make build
```

---

## Submitting Pull Requests

1. **Fork the repository** on GitHub.
2. **Create a feature branch** from `main`:
   ```bash
   git checkout -b feature/my-enhancement
   ```
3. **Commit your changes** with descriptive, imperative commit messages.
4. **Push to your fork** and open a Pull Request against `main`.
5. Clearly describe the problem your PR solves, relevant test coverage, and any methodology implications.

---

## Methodological Invariants

Contributions affecting domain logic, normalization, or revision detection must respect the core project invariants:

- Distinguish the **seven temporal dimensions** (`occurred_at`, `source_updated_at`, `ingested_at`, `first_observed_at`, `last_observed_at`, `detected_at`, `confirmed_at`).
- Keep `payload_hash` free of metadata touches so substantive diffs reflect true business modifications.
- Maintain single-machine efficiency and preserve zero distributed processing dependencies.
