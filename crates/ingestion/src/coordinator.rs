//! Ingestion Coordinator: orchestrates bootstrap and incremental synchronization runs.

use chrono::Utc;
use domain::{
    DataQualityIncident, FieldDifference, NormalizedCrimeRecord, ObservatoryError,
    ObservedRecordVersion, Result, RevisionEvent, RunStatus, SnapshotManifest, SourceCrimeRecord,
    SyncRun, SyncRunType,
};
use metadata_store::MetadataStore;
use normalization::normalize_record;
use parquet_storage::ParquetStorage;
use revision_engine::RevisionEngine;
use std::collections::HashMap;
use uuid::Uuid;

pub struct IngestionCoordinator {
    dataset_id: String,
    engine: RevisionEngine,
    metadata_store: MetadataStore,
    storage: ParquetStorage,
    // In-memory lookup cache of latest observed record versions for fast current-state resolution
    current_versions: std::sync::RwLock<HashMap<String, ObservedRecordVersion>>,
}

impl IngestionCoordinator {
    pub fn new(
        dataset_id: impl Into<String>,
        metadata_store: MetadataStore,
        storage: ParquetStorage,
    ) -> Self {
        let dataset_id = dataset_id.into();
        let engine = RevisionEngine::new(&dataset_id);
        Self {
            dataset_id,
            engine,
            metadata_store,
            storage,
            current_versions: std::sync::RwLock::new(HashMap::new()),
        }
    }

    /// Pre-populates the in-memory cache with current observed versions.
    pub fn populate_cache(&self, versions: Vec<ObservedRecordVersion>) {
        let mut map = self.current_versions.write().unwrap();
        for v in versions {
            map.insert(v.record_id.clone(), v);
        }
    }

    /// Executes the initial historical bootstrap ingestion.
    pub fn run_bootstrap(&self, source_records: &[SourceCrimeRecord]) -> Result<SyncRun> {
        let run_id = Uuid::new_v4();
        let start_time = Utc::now();

        let mut run = SyncRun {
            run_id,
            dataset_id: self.dataset_id.clone(),
            run_type: SyncRunType::Bootstrap,
            status: RunStatus::Running,
            started_at: start_time,
            completed_at: None,
            duration_ms: None,
            high_water_mark_before: None,
            high_water_mark_after: None,
            records_retrieved: source_records.len() as u64,
            records_accepted: 0,
            records_rejected: 0,
            records_added: 0,
            records_modified: 0,
            metadata_updates: 0,
            records_unchanged: 0,
            bytes_downloaded: 0,
            api_requests: 1,
            retry_count: 0,
            error_message: None,
        };

        self.metadata_store.save_sync_run(&run)?;

        let staging_dir = self.storage.create_staging_dir(run_id)?;

        let mut new_versions = Vec::new();
        let mut new_events = Vec::new();
        let mut max_updated_on = None;

        for raw in source_records {
            match normalize_record(raw) {
                Ok(norm) => {
                    if max_updated_on.is_none() || Some(norm.source_updated_at) > max_updated_on {
                        max_updated_on = Some(norm.source_updated_at);
                    }

                    if let Some(eval) = self
                        .engine
                        .evaluate_record(&norm, None, run_id, start_time, true)
                    {
                        new_versions.push(eval.new_version);
                        new_events.push(eval.event);
                    }
                    run.records_accepted += 1;
                }
                Err(err) => {
                    run.records_rejected += 1;
                    let incident = DataQualityIncident {
                        incident_id: Uuid::new_v4(),
                        dataset_id: self.dataset_id.clone(),
                        run_id: Some(run_id),
                        record_id: Some(raw.id.clone()),
                        rule_name: "NORMALIZATION_FAILURE".to_string(),
                        severity: "WARNING".to_string(),
                        description: err.to_string(),
                        raw_payload: serde_json::to_string(raw).ok(),
                        detected_at: start_time,
                    };
                    let _ = self.metadata_store.save_data_quality_incident(&incident);
                }
            }
        }

        run.records_added = new_events.len() as u64;

        // Write staged Parquet files
        let rev_file = staging_dir.join(format!("rev-{run_id}.parquet"));
        let ver_file = staging_dir.join(format!("records-{run_id}.parquet"));
        let cur_file = staging_dir.join(format!("current-{run_id}.parquet"));

        let rev_bytes = self.storage.write_revision_events(&rev_file, &new_events)?;
        let ver_bytes = self
            .storage
            .write_record_versions(&ver_file, &new_versions)?;
        let cur_bytes = self
            .storage
            .write_record_versions(&cur_file, &new_versions)?;

        // Atomically publish staged run
        let checksum = self.storage.publish_staged_run(run_id)?;

        // Update in-memory cache
        {
            let mut cache = self.current_versions.write().unwrap();
            for v in &new_versions {
                cache.insert(v.record_id.clone(), v.clone());
            }
        }

        // Save durable manifest
        let manifest = SnapshotManifest {
            manifest_id: Uuid::new_v4(),
            dataset_id: self.dataset_id.clone(),
            generation: 1,
            observed_at: start_time,
            record_count: new_versions.len() as u64,
            revision_event_count: new_events.len() as u64,
            source_coverage_start: new_versions
                .first()
                .map(|v| v.normalized_payload.incident_date),
            source_coverage_end: new_versions
                .last()
                .map(|v| v.normalized_payload.incident_date),
            reconciliation_status: "INITIAL_BASELINE".to_string(),
            storage_footprint_bytes: rev_bytes + ver_bytes + cur_bytes,
            schema_version: "v1.0.0".to_string(),
            checksum,
            published_at: Utc::now(),
        };
        self.metadata_store.save_published_manifest(&manifest)?;

        // Update checkpoint
        let last_id = new_versions.last().map(|v| v.record_id.clone());
        self.metadata_store.save_checkpoint(
            &self.dataset_id,
            max_updated_on,
            last_id.as_deref(),
        )?;

        let end_time = Utc::now();
        run.completed_at = Some(end_time);
        run.duration_ms = Some((end_time - start_time).num_milliseconds());
        run.status = RunStatus::Completed;
        run.high_water_mark_after = max_updated_on;
        self.metadata_store.save_sync_run(&run)?;

        Ok(run)
    }

    /// Executes an incremental synchronization run.
    pub fn run_incremental(&self, source_records: &[SourceCrimeRecord]) -> Result<SyncRun> {
        let run_id = Uuid::new_v4();
        let start_time = Utc::now();

        let (hwm_before, _) = self
            .metadata_store
            .get_checkpoint(&self.dataset_id)?
            .unwrap_or((None, None));

        let mut run = SyncRun {
            run_id,
            dataset_id: self.dataset_id.clone(),
            run_type: SyncRunType::Incremental,
            status: RunStatus::Running,
            started_at: start_time,
            completed_at: None,
            duration_ms: None,
            high_water_mark_before: hwm_before,
            high_water_mark_after: None,
            records_retrieved: source_records.len() as u64,
            records_accepted: 0,
            records_rejected: 0,
            records_added: 0,
            records_modified: 0,
            metadata_updates: 0,
            records_unchanged: 0,
            bytes_downloaded: 0,
            api_requests: 1,
            retry_count: 0,
            error_message: None,
        };

        self.metadata_store.save_sync_run(&run)?;

        let staging_dir = self.storage.create_staging_dir(run_id)?;

        let mut new_versions = Vec::new();
        let mut new_events = Vec::new();
        let mut all_diffs = Vec::new();
        let mut max_updated_on = hwm_before;

        let cache = self.current_versions.read().unwrap();

        for raw in source_records {
            match normalize_record(raw) {
                Ok(norm) => {
                    if max_updated_on.is_none() || Some(norm.source_updated_at) > max_updated_on {
                        max_updated_on = Some(norm.source_updated_at);
                    }

                    let prev_version = cache.get(&norm.id);

                    if let Some(eval) =
                        self.engine
                            .evaluate_record(&norm, prev_version, run_id, start_time, false)
                    {
                        match eval.event.event_type {
                            domain::RevisionEventType::RecordAdded => run.records_added += 1,
                            domain::RevisionEventType::RecordModified => run.records_modified += 1,
                            domain::RevisionEventType::MetadataUpdated => run.metadata_updates += 1,
                            _ => {}
                        }
                        all_diffs.extend(eval.field_differences);
                        new_versions.push(eval.new_version);
                        new_events.push(eval.event);
                    } else {
                        run.records_unchanged += 1;
                    }
                    run.records_accepted += 1;
                }
                Err(err) => {
                    run.records_rejected += 1;
                    let incident = DataQualityIncident {
                        incident_id: Uuid::new_v4(),
                        dataset_id: self.dataset_id.clone(),
                        run_id: Some(run_id),
                        record_id: Some(raw.id.clone()),
                        rule_name: "NORMALIZATION_FAILURE".to_string(),
                        severity: "WARNING".to_string(),
                        description: err.to_string(),
                        raw_payload: serde_json::to_string(raw).ok(),
                        detected_at: start_time,
                    };
                    let _ = self.metadata_store.save_data_quality_incident(&incident);
                }
            }
        }
        drop(cache);

        let mut total_footprint = 0;
        if !new_events.is_empty() {
            let rev_file = staging_dir.join(format!("rev-{run_id}.parquet"));
            let diff_file = staging_dir.join(format!("diff-{run_id}.parquet"));
            let ver_file = staging_dir.join(format!("records-{run_id}.parquet"));

            total_footprint += self.storage.write_revision_events(&rev_file, &new_events)?;
            total_footprint += self
                .storage
                .write_field_differences(&diff_file, &all_diffs)?;
            total_footprint += self
                .storage
                .write_record_versions(&ver_file, &new_versions)?;
        }

        let checksum = self.storage.publish_staged_run(run_id)?;

        // Update in-memory cache
        {
            let mut cache = self.current_versions.write().unwrap();
            for v in &new_versions {
                cache.insert(v.record_id.clone(), v.clone());
            }
        }

        // Advance manifest generation
        let prev_manifest = self.metadata_store.get_latest_manifest(&self.dataset_id)?;
        let gen = prev_manifest
            .as_ref()
            .map(|m| m.generation + 1)
            .unwrap_or(1);
        let cur_rec_count = self.current_versions.read().unwrap().len() as u64;
        let total_rev_count = prev_manifest
            .as_ref()
            .map(|m| m.revision_event_count)
            .unwrap_or(0)
            + (new_events.len() as u64);

        let manifest = SnapshotManifest {
            manifest_id: Uuid::new_v4(),
            dataset_id: self.dataset_id.clone(),
            generation: gen,
            observed_at: start_time,
            record_count: cur_rec_count,
            revision_event_count: total_rev_count,
            source_coverage_start: prev_manifest.as_ref().and_then(|m| m.source_coverage_start),
            source_coverage_end: max_updated_on,
            reconciliation_status: "SYNCHRONIZED".to_string(),
            storage_footprint_bytes: total_footprint,
            schema_version: "v1.0.0".to_string(),
            checksum,
            published_at: Utc::now(),
        };
        self.metadata_store.save_published_manifest(&manifest)?;

        let last_id = new_versions.last().map(|v| v.record_id.clone());
        self.metadata_store.save_checkpoint(
            &self.dataset_id,
            max_updated_on,
            last_id.as_deref(),
        )?;

        let end_time = Utc::now();
        run.completed_at = Some(end_time);
        run.duration_ms = Some((end_time - start_time).num_milliseconds());
        run.status = RunStatus::Completed;
        run.high_water_mark_after = max_updated_on;
        self.metadata_store.save_sync_run(&run)?;

        Ok(run)
    }

    pub fn get_current_versions(&self) -> Vec<ObservedRecordVersion> {
        self.current_versions
            .read()
            .unwrap()
            .values()
            .cloned()
            .collect()
    }
}
