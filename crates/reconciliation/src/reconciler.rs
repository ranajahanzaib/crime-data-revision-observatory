//! Reconciliation engine: identity scans, content fingerprint comparison, and missing record lifecycle.

use chrono::Utc;
use domain::{
    NormalizedCrimeRecord, ObservedRecordVersion, ReconciliationRun, ReconciliationScope,
    RecordPresenceStatus, Result, RunStatus, SnapshotManifest, SourceCrimeRecord,
};
use metadata_store::MetadataStore;
use normalization::{compute_payload_hash, normalize_record};
use parquet_storage::ParquetStorage;
use revision_engine::RevisionEngine;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

pub struct ReconciliationCoordinator {
    dataset_id: String,
    engine: RevisionEngine,
    metadata_store: MetadataStore,
    storage: ParquetStorage,
}

impl ReconciliationCoordinator {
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
        }
    }

    /// Reconciles the local observed state against an exhaustive list of source records.
    pub fn run_reconciliation(
        &self,
        scope: ReconciliationScope,
        partition_key: Option<String>,
        source_records: &[SourceCrimeRecord],
        current_local_records: &[ObservedRecordVersion],
    ) -> Result<ReconciliationRun> {
        let run_id = Uuid::new_v4();
        let start_time = Utc::now();

        let mut run = ReconciliationRun {
            run_id,
            dataset_id: self.dataset_id.clone(),
            scope,
            partition_key,
            status: RunStatus::Running,
            started_at: start_time,
            completed_at: None,
            records_examined: source_records.len() as u64,
            missing_candidates_detected: 0,
            missing_confirmed_detected: 0,
            reappeared_records_detected: 0,
            silent_modifications_detected: 0,
            coverage_ratio: 1.0,
            error_message: None,
        };

        self.metadata_store.save_reconciliation_run(&run)?;

        let staging_dir = self.storage.create_staging_dir(run_id)?;

        let mut source_map: HashMap<String, NormalizedCrimeRecord> = HashMap::new();
        for raw in source_records {
            if let Ok(norm) = normalize_record(raw) {
                source_map.insert(norm.id.clone(), norm);
            }
        }

        let local_map: HashMap<String, &ObservedRecordVersion> = current_local_records
            .iter()
            .map(|r| (r.record_id.clone(), r))
            .collect();

        let mut new_versions = Vec::new();
        let mut new_events = Vec::new();

        // 1. Check for missing records (present in local, absent in source)
        for (local_id, local_ver) in &local_map {
            if !source_map.contains_key(local_id) {
                // Record is absent from source!
                if local_ver.presence_status != RecordPresenceStatus::MissingConfirmed {
                    let absences = self
                        .metadata_store
                        .record_missing_candidate(local_id, start_time)?;
                    let eval = self
                        .engine
                        .evaluate_absence(local_ver, absences, run_id, start_time);
                    if eval.new_version.presence_status == RecordPresenceStatus::MissingConfirmed {
                        run.missing_confirmed_detected += 1;
                    } else {
                        run.missing_candidates_detected += 1;
                    }
                    new_versions.push(eval.new_version);
                    new_events.push(eval.event);
                }
            }
        }

        // 2. Check for silent modifications and reappearances
        for (src_id, src_rec) in &source_map {
            if let Some(local_ver) = local_map.get(src_id) {
                let src_hash = compute_payload_hash(src_rec);
                if src_hash != local_ver.payload_hash {
                    // Content changed silently (or normally)!
                    if let Some(eval) = self.engine.evaluate_record(
                        src_rec,
                        Some(local_ver),
                        run_id,
                        start_time,
                        false,
                    ) {
                        run.silent_modifications_detected += 1;
                        new_versions.push(eval.new_version);
                        new_events.push(eval.event);
                    }
                } else if local_ver.presence_status == RecordPresenceStatus::MissingCandidate
                    || local_ver.presence_status == RecordPresenceStatus::MissingConfirmed
                {
                    // Reappearance!
                    let _ = self.metadata_store.clear_missing_record(src_id);
                    if let Some(eval) = self.engine.evaluate_record(
                        src_rec,
                        Some(local_ver),
                        run_id,
                        start_time,
                        false,
                    ) {
                        run.reappeared_records_detected += 1;
                        new_versions.push(eval.new_version);
                        new_events.push(eval.event);
                    }
                }
            }
        }

        let mut total_footprint = 0;
        if !new_events.is_empty() {
            let rev_file = staging_dir.join(format!("rev-{run_id}.parquet"));
            let ver_file = staging_dir.join(format!("records-{run_id}.parquet"));
            total_footprint += self.storage.write_revision_events(&rev_file, &new_events)?;
            total_footprint += self
                .storage
                .write_record_versions(&ver_file, &new_versions)?;
        }

        let checksum = self.storage.publish_staged_run(run_id)?;

        let prev_manifest = self.metadata_store.get_latest_manifest(&self.dataset_id)?;
        let gen = prev_manifest
            .as_ref()
            .map(|m| m.generation + 1)
            .unwrap_or(1);
        let manifest = SnapshotManifest {
            manifest_id: Uuid::new_v4(),
            dataset_id: self.dataset_id.clone(),
            generation: gen,
            observed_at: start_time,
            record_count: current_local_records.len() as u64,
            revision_event_count: prev_manifest
                .as_ref()
                .map(|m| m.revision_event_count)
                .unwrap_or(0)
                + (new_events.len() as u64),
            source_coverage_start: prev_manifest.as_ref().and_then(|m| m.source_coverage_start),
            source_coverage_end: Some(start_time),
            reconciliation_status: format!("RECONCILED_{:?}", scope),
            storage_footprint_bytes: total_footprint,
            schema_version: "v1.0.0".to_string(),
            checksum,
            published_at: Utc::now(),
        };
        self.metadata_store.save_published_manifest(&manifest)?;

        let end_time = Utc::now();
        run.completed_at = Some(end_time);
        run.status = RunStatus::Completed;
        self.metadata_store.save_reconciliation_run(&run)?;

        Ok(run)
    }
}
