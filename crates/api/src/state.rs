//! API Server State.

use analytics::AnalyticsEngine;
use ingestion::IngestionCoordinator;
use metadata_store::MetadataStore;
use parquet_storage::ParquetStorage;
use reconciliation::ReconciliationCoordinator;
use source_socrata::SyntheticSimulator;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub analytics: Arc<AnalyticsEngine>,
    pub metadata_store: MetadataStore,
    pub storage: ParquetStorage,
    pub ingestion: Arc<IngestionCoordinator>,
    pub reconciliation: Arc<ReconciliationCoordinator>,
    pub dataset_id: String,
}

impl AppState {
    pub fn new(
        analytics: Arc<AnalyticsEngine>,
        metadata_store: MetadataStore,
        storage: ParquetStorage,
        ingestion: Arc<IngestionCoordinator>,
        reconciliation: Arc<ReconciliationCoordinator>,
    ) -> Self {
        Self {
            analytics,
            metadata_store,
            storage,
            ingestion,
            reconciliation,
            dataset_id: "chicago-crimes".to_string(),
        }
    }
}
