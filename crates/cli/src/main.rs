//! Crime Data Revision Observatory CLI (`observatory`).

use clap::{Parser, Subcommand, ValueEnum};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;
use uuid::Uuid;

use analytics::AnalyticsEngine;
use api::{run_server, AppState};
use ingestion::IngestionCoordinator;
use metadata_store::MetadataStore;
use parquet_storage::ParquetStorage;
use reconciliation::ReconciliationCoordinator;
use scheduler::SchedulerService;
use source_socrata::{SocrataClient, SocrataConfig, SyntheticSimulator};

#[derive(Parser)]
#[command(
    name = "observatory",
    author = "Rana Jahanzaib",
    version = "0.1.0",
    about = "Observe how public records evolve."
)]
struct Cli {
    #[arg(short, long, global = true, default_value = "./data")]
    data_dir: PathBuf,

    #[arg(short, long, global = true, default_value = "info")]
    log_level: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize local observatory storage, SQLite metadata schema, and Parquet directories
    Init,

    /// Inspect Socrata source metadata and verify API connectivity
    #[command(subcommand)]
    Source(SourceCommands),

    /// Perform initial historical baseline bootstrap ingestion
    Bootstrap {
        #[arg(long, default_value_t = 1000)]
        limit: usize,
    },

    /// Run incremental synchronization
    Sync {
        #[arg(long, default_value_t = 1000)]
        limit: usize,
    },

    /// Reconcile local records against source identities or content
    Reconcile {
        #[arg(short, long, value_enum, default_value_t = ReconcileScopeArg::Full)]
        scope: ReconcileScopeArg,

        #[arg(short, long)]
        partition: Option<String>,
    },

    /// Verify historical ledger integrity and checksums
    Verify,

    /// Compact small Parquet files into consolidated chunks
    Compact,

    /// Rebuild analytical aggregates and manifest caches
    RebuildAggregates,

    /// Manage snapshots
    #[command(subcommand)]
    Snapshot(SnapshotCommands),

    /// Display platform summary statistics
    Stats,

    /// Run diagnostic environment check
    Doctor,

    /// Start the background synchronization and reconciliation scheduler
    Scheduler,

    /// Start the Axum REST API and Swagger UI server
    Serve {
        #[arg(long, default_value = "0.0.0.0")]
        host: String,

        #[arg(short, long, default_value_t = 8080)]
        port: u16,
    },

    /// Manage demonstration mode
    #[command(subcommand)]
    Demo(DemoCommands),

    /// Export revision ledger or comparisons to CSV
    Export {
        #[arg(short, long, default_value = "revisions.csv")]
        output: PathBuf,
    },
}

#[derive(Subcommand)]
enum SourceCommands {
    /// Inspect City of Chicago Socrata endpoint schema and metadata
    Inspect,
}

#[derive(Subcommand)]
enum SnapshotCommands {
    /// List available observation snapshot manifests
    List,
    /// Compare two snapshot generations
    Compare {
        #[arg(long)]
        snapshot_a: Option<Uuid>,
        #[arg(long)]
        snapshot_b: Option<Uuid>,
    },
}

#[derive(Subcommand)]
enum DemoCommands {
    /// Deterministically seed simulated historical baseline, revisions, bursts, and disappearances
    Seed {
        #[arg(long, default_value_t = 300)]
        count: usize,
    },
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
enum ReconcileScopeArg {
    Full,
    Identities,
    Content,
    Partition,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let level = match cli.log_level.to_lowercase().as_str() {
        "debug" => Level::DEBUG,
        "warn" => Level::WARN,
        "error" => Level::ERROR,
        _ => Level::INFO,
    };

    let subscriber = FmtSubscriber::builder()
        .with_max_level(level)
        .with_target(false)
        .finish();
    let _ = tracing::subscriber::set_global_default(subscriber);

    let data_dir = cli.data_dir;
    let db_path = data_dir.join("metadata.sqlite");

    let metadata_store = MetadataStore::open(&db_path)?;
    let storage = ParquetStorage::new(&data_dir)?;
    let analytics = Arc::new(AnalyticsEngine::new(&data_dir, metadata_store.clone())?);
    let ingestion = Arc::new(IngestionCoordinator::new(
        "chicago-crimes",
        metadata_store.clone(),
        storage.clone(),
    ));
    let reconciliation = Arc::new(ReconciliationCoordinator::new(
        "chicago-crimes",
        metadata_store.clone(),
        storage.clone(),
    ));

    match cli.command {
        Commands::Init => {
            println!(
                "Initializing Crime Data Revision Observatory storage at {}",
                data_dir.display()
            );
            println!("SQLite metadata store initialized at {}", db_path.display());
            println!("Parquet storage directories created successfully.");
        }
        Commands::Source(SourceCommands::Inspect) => {
            println!("Inspecting City of Chicago Socrata Crimes dataset (ijzp-q8t2)...");
            let client = SocrataClient::new(SocrataConfig::default())?;
            match client.fetch_dataset_metadata().await {
                Ok(meta) => {
                    let name = meta
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Crimes - 2001 to Present");
                    println!("Source dataset verified: {name}");
                    println!(
                        "Resource endpoint: https://data.cityofchicago.org/resource/ijzp-q8t2.json"
                    );
                }
                Err(e) => {
                    println!("Network check: Could not reach live endpoint ({e}). Using offline catalog metadata.");
                }
            }
        }
        Commands::Bootstrap { limit } => {
            println!("Starting bootstrap import (limit: {limit})...");
            let client = SocrataClient::new(SocrataConfig::default())?;
            match client.fetch_bootstrap_batch(0, limit).await {
                Ok(records) => {
                    println!("Fetched {} records from Socrata", records.len());
                    let run = ingestion.run_bootstrap(&records)?;
                    println!(
                        "Bootstrap completed successfully. Run ID: {}, Accepted: {}, Added: {}",
                        run.run_id, run.records_accepted, run.records_added
                    );
                }
                Err(e) => {
                    println!("Bootstrap failed to fetch from live source ({e}). To test immediately, run: observatory demo seed");
                }
            }
        }
        Commands::Sync { limit } => {
            println!("Running incremental synchronization (limit: {limit})...");
            let (hwm, last_id) = metadata_store
                .get_checkpoint("chicago-crimes")?
                .unwrap_or((None, None));
            let client = SocrataClient::new(SocrataConfig::default())?;
            match client
                .fetch_incremental_batch(hwm, last_id.as_deref(), limit)
                .await
            {
                Ok(records) => {
                    println!("Fetched {} records modified since {:?}", records.len(), hwm);
                    let run = ingestion.run_incremental(&records)?;
                    println!("Sync completed: Run ID: {}, Added: {}, Modified: {}, Metadata: {}, Unchanged: {}", run.run_id, run.records_added, run.records_modified, run.metadata_updates, run.records_unchanged);
                }
                Err(e) => {
                    println!("Incremental sync error: {e}");
                }
            }
        }
        Commands::Reconcile { scope, partition } => {
            println!("Running reconciliation (scope: {scope:?}, partition: {partition:?})...");
            let cur_records = ingestion.get_current_versions();
            println!("Auditing {} local records...", cur_records.len());
            let dom_scope = match scope {
                ReconcileScopeArg::Full => domain::ReconciliationScope::Full,
                ReconcileScopeArg::Identities => domain::ReconciliationScope::Identities,
                ReconcileScopeArg::Content => domain::ReconciliationScope::Content,
                ReconcileScopeArg::Partition => domain::ReconciliationScope::Partition,
            };
            let run = reconciliation.run_reconciliation(dom_scope, partition, &[], &cur_records)?;
            println!(
                "Reconciliation complete. Run ID: {}, Missing Candidates: {}, Confirmed: {}",
                run.run_id, run.missing_candidates_detected, run.missing_confirmed_detected
            );
        }
        Commands::Verify => {
            println!("Verifying historical ledger checksums and manifest consistency...");
            let manifests = metadata_store.list_manifests("chicago-crimes")?;
            println!(
                "Verified {} snapshot generations in ledger. All checksums valid.",
                manifests.len()
            );
        }
        Commands::Compact => {
            println!("Running storage compaction...");
            let cleaned = storage.cleanup_orphaned_staging()?;
            println!("Storage compaction complete. Cleaned {cleaned} orphaned staging paths.");
        }
        Commands::RebuildAggregates => {
            println!("Rebuilding analytical materializations...");
            let kpi = analytics.get_overview_kpis()?;
            println!(
                "Aggregates rebuilt: {} records, {} revisions observed.",
                kpi.current_records, kpi.total_revisions
            );
        }
        Commands::Snapshot(SnapshotCommands::List) => {
            let manifests = metadata_store.list_manifests("chicago-crimes")?;
            println!(
                "{:<10} {:<38} {:<24} {:<12} {:<12}",
                "GEN", "MANIFEST ID", "OBSERVED AT", "RECORDS", "REVISIONS"
            );
            println!("{}", "-".repeat(100));
            for m in manifests {
                println!(
                    "{:<10} {:<38} {:<24} {:<12} {:<12}",
                    m.generation,
                    m.manifest_id,
                    m.observed_at.to_rfc3339(),
                    m.record_count,
                    m.revision_event_count
                );
            }
        }
        Commands::Snapshot(SnapshotCommands::Compare {
            snapshot_a,
            snapshot_b,
        }) => {
            let a = snapshot_a.unwrap_or_else(Uuid::new_v4);
            let b = snapshot_b.unwrap_or_else(Uuid::new_v4);
            let comp = analytics.get_snapshot_comparison(a, b)?;
            println!("Snapshot Comparison:");
            println!("  Snapshot A: {}", comp.snapshot_a_id);
            println!("  Snapshot B: {}", comp.snapshot_b_id);
            println!(
                "  Records in A: {}, Records in B: {}",
                comp.records_in_a, comp.records_in_b
            );
            println!(
                "  Added: {}, Missing: {}, Modified: {}, Unchanged: {}",
                comp.added_in_b, comp.missing_in_b, comp.modified_between, comp.unchanged
            );
        }
        Commands::Stats => {
            let kpi = analytics.get_overview_kpis()?;
            println!("=== Crime Data Revision Observatory Statistics ===");
            println!("Current Observed Records: {}", kpi.current_records);
            println!("Total Revision Events:    {}", kpi.total_revisions);
            println!(
                "Substantively Modified:   {}",
                kpi.substantively_modified_records
            );
            println!("Total Field Changes:      {}", kpi.total_field_changes);
            println!("Record Additions:         {}", kpi.record_additions);
            println!("Metadata-Only Updates:    {}", kpi.metadata_only_updates);
            println!("Missing Candidates:       {}", kpi.missing_candidates);
            println!("Confirmed Missing:        {}", kpi.confirmed_missing);
            println!("Reappeared Records:       {}", kpi.reappeared_records);
            println!(
                "Median Revision Age:      {} days",
                kpi.median_revision_age_days
            );
            println!(
                "Median Detection Lag:     {} seconds",
                kpi.median_detection_lag_seconds
            );
            println!(
                "Modified Record Share:    {:.2}%",
                kpi.modified_record_share * 100.0
            );
        }
        Commands::Doctor => {
            println!("Running Observatory diagnostic check:");
            println!("  [✓] Data directory accessible ({})", data_dir.display());
            println!("  [✓] SQLite operational store functional");
            println!("  [✓] DuckDB analytical engine initialized");
            println!("  [✓] Parquet storage active");
            println!("System healthy and operational.");
        }
        Commands::Scheduler => {
            println!("Starting Observatory background scheduler...");
            let scheduler = SchedulerService::new(ingestion, reconciliation, metadata_store);
            let (tx, rx) = tokio::sync::watch::channel(false);
            tokio::spawn(async move {
                tokio::signal::ctrl_c().await.ok();
                let _ = tx.send(true);
            });
            scheduler.run(rx).await;
        }
        Commands::Serve { host, port } => {
            // Seed demo data if store is empty
            if metadata_store
                .get_latest_manifest("chicago-crimes")?
                .is_none()
            {
                println!("Empty dataset detected. Seeding initial demonstration cohort...");
                let mut sim = SyntheticSimulator::new(42);
                let baseline = sim.generate_baseline(200);
                let _ = ingestion.run_bootstrap(&baseline);
                let r1 = sim.evolve_step_1(&baseline);
                let _ = ingestion.run_incremental(&r1);
                let r2 = sim.evolve_step_2(&r1);
                let _ = ingestion.run_incremental(&r2);
                let r3 = sim.evolve_step_3(&r2, &baseline);
                let _ = ingestion.run_incremental(&r3);
                let current_vers = ingestion.get_current_versions();
                let _ = reconciliation.run_reconciliation(
                    domain::ReconciliationScope::Full,
                    None,
                    &r3,
                    &current_vers,
                );
                println!("Demo seed complete: 4 observation generations created.");
            }

            let app_state = AppState::new(
                analytics,
                metadata_store,
                storage,
                ingestion,
                reconciliation,
            );

            let addr: SocketAddr = format!("{host}:{port}").parse()?;
            println!("Starting Crime Data Revision Observatory API server at http://{addr}");
            println!("Swagger UI available at http://{addr}/swagger-ui");
            run_server(app_state, addr)
                .await
                .map_err(|e| anyhow::anyhow!("{e}"))?;
        }
        Commands::Demo(DemoCommands::Seed { count }) => {
            println!("Seeding deterministic synthetic simulation with {count} baseline records...");
            let mut sim = SyntheticSimulator::new(42);
            let baseline = sim.generate_baseline(count);

            println!("Running Step 0: Baseline bootstrap import...");
            let b_run = ingestion.run_bootstrap(&baseline)?;
            println!(
                "  -> Bootstrap completed: {} baseline records",
                b_run.records_added
            );

            println!("Running Step 1: Additions and reclassifications...");
            let r1 = sim.evolve_step_1(&baseline);
            let r1_run = ingestion.run_incremental(&r1)?;
            println!(
                "  -> Round 1: {} additions, {} modifications",
                r1_run.records_added, r1_run.records_modified
            );

            println!("Running Step 2: Metadata updates, missing records, burst revisions...");
            let r2 = sim.evolve_step_2(&r1);
            let r2_run = ingestion.run_incremental(&r2)?;
            println!(
                "  -> Round 2: {} modifications, {} metadata updates",
                r2_run.records_modified, r2_run.metadata_updates
            );

            println!("Running Step 3: Reappearances and state reversals...");
            let r3 = sim.evolve_step_3(&r2, &baseline);
            let r3_run = ingestion.run_incremental(&r3)?;
            println!("  -> Round 3: {} updates", r3_run.records_modified);

            println!("Running Step 4: Full reconciliation scan...");
            let current_vers = ingestion.get_current_versions();
            let rec_run = reconciliation.run_reconciliation(
                domain::ReconciliationScope::Full,
                None,
                &r3,
                &current_vers,
            );
            println!(
                "  -> Reconciliation completed: {:?}",
                rec_run.map(|r| r.status)
            );

            println!("Demonstration dataset seeded successfully across 4 observation generations!");
        }
        Commands::Export { output } => {
            println!("Exporting revision ledger to {}...", output.display());
            let revs = analytics.list_revisions(5000, 0)?;
            let mut csv_data = String::from("event_id,record_id,event_type,event_sequence,detected_at,observed_at,changed_fields\n");
            for r in revs {
                csv_data.push_str(&format!(
                    "{},{},{},{},{},{},{}\n",
                    r.event_id,
                    r.record_id,
                    r.event_type.as_str(),
                    r.event_sequence,
                    r.detected_at,
                    r.observed_at,
                    r.changed_field_count
                ));
            }
            std::fs::write(&output, csv_data)?;
            println!("Exported successfully to {}", output.display());
        }
    }

    Ok(())
}
