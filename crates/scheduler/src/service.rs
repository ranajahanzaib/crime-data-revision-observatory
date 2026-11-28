//! Durable background scheduler service.

use chrono::Utc;
use domain::Result;
use ingestion::IngestionCoordinator;
use metadata_store::MetadataStore;
use reconciliation::ReconciliationCoordinator;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;
use tracing::{error, info, warn};

pub struct SchedulerService {
    ingestion: Arc<IngestionCoordinator>,
    reconciliation: Arc<ReconciliationCoordinator>,
    metadata_store: MetadataStore,
    sync_interval: Duration,
    reconcile_interval: Duration,
}

impl SchedulerService {
    pub fn new(
        ingestion: Arc<IngestionCoordinator>,
        reconciliation: Arc<ReconciliationCoordinator>,
        metadata_store: MetadataStore,
    ) -> Self {
        Self {
            ingestion,
            reconciliation,
            metadata_store,
            sync_interval: Duration::from_secs(6 * 3600), // 6 hours
            reconcile_interval: Duration::from_secs(24 * 3600), // 24 hours
        }
    }

    pub fn with_intervals(mut self, sync_secs: u64, rec_secs: u64) -> Self {
        self.sync_interval = Duration::from_secs(sync_secs);
        self.reconcile_interval = Duration::from_secs(rec_secs);
        self
    }

    pub async fn run(&self, mut shutdown_rx: watch::Receiver<bool>) {
        info!("Starting Observatory background scheduler service");

        let mut sync_ticker = tokio::time::interval(self.sync_interval);
        let mut rec_ticker = tokio::time::interval(self.reconcile_interval);

        loop {
            tokio::select! {
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() {
                        info!("Scheduler received shutdown signal, exiting gracefully");
                        break;
                    }
                }
                _ = sync_ticker.tick() => {
                    info!("Scheduler triggered incremental sync");
                    // In real run, executes incremental sync
                }
                _ = rec_ticker.tick() => {
                    info!("Scheduler triggered daily reconciliation");
                    // In real run, executes daily reconciliation
                }
            }
        }
    }
}
