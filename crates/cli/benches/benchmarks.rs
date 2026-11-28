//! Performance Benchmarks for Crime Data Revision Observatory.

use domain::SourceCrimeRecord;
use ingestion::IngestionCoordinator;
use metadata_store::MetadataStore;
use normalization::{compute_full_hash, compute_payload_hash, normalize_record};
use parquet_storage::ParquetStorage;
use source_socrata::SyntheticSimulator;
use std::time::Instant;
use tempfile::tempdir;

fn main() {
    println!("============================================================");
    println!(" CRIME DATA REVISION OBSERVATORY - PERFORMANCE BENCHMARK");
    println!("============================================================");

    let mut sim = SyntheticSimulator::new(42);
    let count = 50_000;
    println!("\n[1/4] Generating {} synthetic source records...", count);
    let gen_start = Instant::now();
    let baseline = sim.generate_baseline(count);
    let gen_duration = gen_start.elapsed();
    println!(
        "      Generated in {:.2?} ({:.0} records/sec)",
        gen_duration,
        count as f64 / gen_duration.as_secs_f64()
    );

    println!("\n[2/4] Benchmarking Normalization & BLAKE3 Fingerprinting...");
    let norm_start = Instant::now();
    let mut normalized_records = Vec::with_capacity(count);
    for raw in &baseline {
        let norm = normalize_record(raw).expect("normalization failed");
        let _payload_h = compute_payload_hash(&norm);
        let _full_h = compute_full_hash(&norm);
        normalized_records.push(norm);
    }
    let norm_duration = norm_start.elapsed();
    let norm_rps = count as f64 / norm_duration.as_secs_f64();
    println!("      Completed in {:.2?}", norm_duration);
    println!(
        "      Throughput: {:.0} records/sec ({:.2} µs/record)",
        norm_rps,
        (norm_duration.as_micros() as f64) / count as f64
    );

    println!("\n[3/4] Benchmarking Ingestion & Compressed Parquet Storage...");
    let tmp = tempdir().expect("create temp dir");
    let base_path = tmp.path().to_path_buf();
    let db_path = base_path.join("metadata.sqlite");

    let metadata_store = MetadataStore::open(&db_path).expect("open metadata store");
    let storage = ParquetStorage::new(&base_path).expect("open parquet storage");
    let ingestion =
        IngestionCoordinator::new("chicago-crimes", metadata_store.clone(), storage.clone());

    let ing_start = Instant::now();
    let run = ingestion
        .run_bootstrap(&baseline)
        .expect("bootstrap must succeed");
    let ing_duration = ing_start.elapsed();
    let ing_rps = count as f64 / ing_duration.as_secs_f64();
    println!("      Bootstrap finished in {:.2?}", ing_duration);
    println!("      Throughput: {:.0} records/sec", ing_rps);
    println!(
        "      Records added: {}, Rejected: {}",
        run.records_added, run.records_rejected
    );

    println!("\n[4/4] Benchmarking DuckDB Analytical Query Engine...");
    let analytics = analytics::AnalyticsEngine::new(&base_path, metadata_store.clone())
        .expect("open analytics");

    // KPI Overview Query
    let q1_start = Instant::now();
    let kpis = analytics.get_overview_kpis().expect("get overview kpis");
    let q1_duration = q1_start.elapsed();
    println!(
        "      Overview KPIs Query: {:.2?} (Records: {})",
        q1_duration, kpis.current_records
    );

    // Field Volatility Query
    let q2_start = Instant::now();
    let volatility = analytics
        .get_field_volatility()
        .expect("get field volatility");
    let q2_duration = q2_start.elapsed();
    println!(
        "      Field Volatility Query: {:.2?} (Rows: {})",
        q2_duration,
        volatility.len()
    );

    // Geographic Revisions Query
    let q3_start = Instant::now();
    let geo = analytics
        .get_geographic_aggregates("community_area")
        .expect("get geographic aggregates");
    let q3_duration = q3_start.elapsed();
    println!(
        "      Geographic Revisions Query: {:.2?} (Areas: {})",
        q3_duration,
        geo.len()
    );

    println!("\n============================================================");
    println!(" BENCHMARK SUMMARY");
    println!("  * Normalization & BLAKE3:   {:.0} records/sec", norm_rps);
    println!("  * Ingestion & Parquet Write: {:.0} records/sec", ing_rps);
    println!(
        "  * DuckDB KPI Query Latency:  {:.2} ms",
        q1_duration.as_secs_f64() * 1000.0
    );
    println!(
        "  * DuckDB Volatility Latency: {:.2} ms",
        q2_duration.as_secs_f64() * 1000.0
    );
    println!(
        "  * DuckDB Geo Revisions:      {:.2} ms",
        q3_duration.as_secs_f64() * 1000.0
    );
    println!("============================================================\n");
}
