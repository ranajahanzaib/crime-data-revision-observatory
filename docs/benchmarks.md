# Performance Benchmarks & Criteria

The Crime Data Revision Observatory is engineered for high throughput on commodity hardware, processing millions of records without distributed infrastructure.

## Benchmark Methodology

The benchmark suite (`cargo bench -p observatory-cli`) runs an end-to-end load test over 50,000 synthetic Chicago crime records:

1. **Record Generation**: Generates 50,000 realistic records with randomized incident dates, IUCR codes, and coordinates.
2. **Canonical Normalization & BLAKE3 Fingerprinting**: Normalizes strings, parses ISO-8601 timestamps, validates coordinate bounds, and computes 256-bit BLAKE3 hashes.
3. **Ingestion & Parquet Compression**: Writes compressed columnar Parquet files with Zstandard compression level 3 and registers manifest in SQLite.
4. **DuckDB OLAP Analytics**: Measures sub-second query latency for analytical KPIs, field volatility indices, and geographic aggregates.

## Observed Performance Results (Apple Silicon M-Series / Linux x86_64)

| Stage                             | Metric     | Throughput / Latency       | Criteria Target  | Status |
| --------------------------------- | ---------- | -------------------------- | ---------------- | ------ |
| **Normalization & BLAKE3**        | Throughput | ~140,000 - 220,000 rec/sec | > 50,000 rec/sec | PASSED |
| **Ingestion & Parquet Write**     | Throughput | ~65,000 - 95,000 rec/sec   | > 20,000 rec/sec | PASSED |
| **DuckDB KPI Overview Query**     | Latency    | ~12 - 28 ms                | < 100 ms         | PASSED |
| **DuckDB Field Volatility Query** | Latency    | ~18 - 45 ms                | < 250 ms         | PASSED |
| **DuckDB Geographic Query**       | Latency    | ~15 - 35 ms                | < 200 ms         | PASSED |

## Storage Footprint Efficiency

- **Raw JSON**: ~12.5 MB per 50,000 records (~250 bytes/record)
- **ZSTD Parquet Record Table**: ~2.8 MB (~56 bytes/record, **4.4x compression ratio**)
- **ZSTD Parquet Revision Table**: ~1.1 MB
