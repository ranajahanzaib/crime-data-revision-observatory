//! End-to-end integration tests for the Crime Data Revision Observatory.

use chrono::Utc;
use domain::{ReconciliationScope, SourceCrimeRecord};
use ingestion::IngestionCoordinator;
use metadata_store::MetadataStore;
use parquet_storage::ParquetStorage;
use reconciliation::ReconciliationCoordinator;
use source_socrata::SyntheticSimulator;
use std::sync::Arc;
use tempfile::tempdir;

#[test]
fn test_end_to_end_ingestion_and_reconciliation_pipeline() {
    let tmp = tempdir().expect("create temp dir");
    let base_path = tmp.path().to_path_buf();
    let db_path = base_path.join("metadata.sqlite");

    let metadata_store = MetadataStore::open(&db_path).expect("open metadata store");
    let storage = ParquetStorage::new(&base_path).expect("open parquet storage");

    let ingestion =
        IngestionCoordinator::new("chicago-crimes", metadata_store.clone(), storage.clone());
    let reconciliation =
        ReconciliationCoordinator::new("chicago-crimes", metadata_store.clone(), storage.clone());

    let mut sim = SyntheticSimulator::new(12345);

    // 1. Establish Baseline Cohort (100 records)
    let baseline = sim.generate_baseline(100);
    let run1 = ingestion
        .run_bootstrap(&baseline)
        .expect("bootstrap must succeed");
    assert_eq!(run1.records_retrieved, 100);
    assert_eq!(run1.records_added, 100);
    assert_eq!(run1.records_modified, 0);

    let m1 = metadata_store
        .get_latest_manifest("chicago-crimes")
        .unwrap()
        .unwrap();
    assert_eq!(m1.generation, 1);
    assert_eq!(m1.record_count, 100);

    // 2. Incremental Sync Round 1 (Additions & Substantive Reclassifications)
    let round1 = sim.evolve_step_1(&baseline);
    let run2 = ingestion
        .run_incremental(&round1)
        .expect("incremental sync 1 must succeed");
    assert_eq!(run2.records_added, 30);
    assert_eq!(run2.records_modified, 17);
    assert_eq!(run2.metadata_updates, 3);

    let m2 = metadata_store
        .get_latest_manifest("chicago-crimes")
        .unwrap()
        .unwrap();
    assert_eq!(m2.generation, 2);
    assert_eq!(m2.record_count, 130);

    // 3. Idempotent re-run on unchanged round1 -> 0 added, 0 modified
    let run2_idempotent = ingestion
        .run_incremental(&round1)
        .expect("idempotent sync must succeed");
    assert_eq!(run2_idempotent.records_added, 0);
    assert_eq!(run2_idempotent.records_modified, 0);
    assert_eq!(run2_idempotent.records_unchanged, 130);

    // 4. Incremental Sync Round 2 (Metadata updates & Bursts)
    let round2 = sim.evolve_step_2(&round1);
    let run3 = ingestion
        .run_incremental(&round2)
        .expect("incremental sync 2 must succeed");
    assert!(run3.metadata_updates >= 10);

    // 5. Reconciliation Scan -> Missing records detected
    let current_vers = ingestion.get_current_versions();
    let rec_run = reconciliation
        .run_reconciliation(ReconciliationScope::Full, None, &round2, &current_vers)
        .expect("reconciliation must succeed");

    assert!(rec_run.missing_candidates_detected > 0);

    // 6. Analytics Verification via DuckDB
    let analytics = analytics::AnalyticsEngine::new(&base_path, metadata_store.clone()).unwrap();
    let kpi = analytics.get_overview_kpis().unwrap();
    assert!(kpi.current_records > 0);
    assert!(kpi.total_revisions > 0);
    assert!(kpi.substantively_modified_records > 0);
}
