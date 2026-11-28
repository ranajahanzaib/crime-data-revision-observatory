//! SQLite operational metadata store for the Crime Data Revision Observatory.

use chrono::{DateTime, Utc};
use domain::{
    DataQualityIncident, ObservatoryError, ReconciliationRun, ReconciliationScope, Result,
    RunStatus, SnapshotManifest, SyncRun, SyncRunType,
};
use rusqlite::{params, Connection};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Clone)]
pub struct MetadataStore {
    db_path: PathBuf,
    conn: Arc<Mutex<Connection>>,
}

impl MetadataStore {
    pub fn open(db_path: impl AsRef<Path>) -> Result<Self> {
        let db_path = db_path.as_ref().to_path_buf();
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(&db_path)
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        // Enable WAL mode, busy timeout, and foreign keys
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA busy_timeout = 5000;
             PRAGMA foreign_keys = ON;
             PRAGMA synchronous = NORMAL;",
        )
        .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        let store = Self {
            db_path,
            conn: Arc::new(Mutex::new(conn)),
        };

        store.init_schema()?;
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;
        let store = Self {
            db_path: PathBuf::from(":memory:"),
            conn: Arc::new(Mutex::new(conn)),
        };
        store.init_schema()?;
        Ok(store)
    }

    fn init_schema(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS checkpoints (
                dataset_id TEXT PRIMARY KEY,
                high_water_mark TEXT,
                last_record_id TEXT,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS sync_runs (
                run_id TEXT PRIMARY KEY,
                dataset_id TEXT NOT NULL,
                run_type TEXT NOT NULL,
                status TEXT NOT NULL,
                started_at TEXT NOT NULL,
                completed_at TEXT,
                duration_ms INTEGER,
                high_water_mark_before TEXT,
                high_water_mark_after TEXT,
                records_retrieved INTEGER NOT NULL DEFAULT 0,
                records_accepted INTEGER NOT NULL DEFAULT 0,
                records_rejected INTEGER NOT NULL DEFAULT 0,
                records_added INTEGER NOT NULL DEFAULT 0,
                records_modified INTEGER NOT NULL DEFAULT 0,
                metadata_updates INTEGER NOT NULL DEFAULT 0,
                records_unchanged INTEGER NOT NULL DEFAULT 0,
                bytes_downloaded INTEGER NOT NULL DEFAULT 0,
                api_requests INTEGER NOT NULL DEFAULT 0,
                retry_count INTEGER NOT NULL DEFAULT 0,
                error_message TEXT
            );

            CREATE TABLE IF NOT EXISTS reconciliation_runs (
                run_id TEXT PRIMARY KEY,
                dataset_id TEXT NOT NULL,
                scope TEXT NOT NULL,
                partition_key TEXT,
                status TEXT NOT NULL,
                started_at TEXT NOT NULL,
                completed_at TEXT,
                records_examined INTEGER NOT NULL DEFAULT 0,
                missing_candidates_detected INTEGER NOT NULL DEFAULT 0,
                missing_confirmed_detected INTEGER NOT NULL DEFAULT 0,
                reappeared_records_detected INTEGER NOT NULL DEFAULT 0,
                silent_modifications_detected INTEGER NOT NULL DEFAULT 0,
                coverage_ratio REAL NOT NULL DEFAULT 0.0,
                error_message TEXT
            );

            CREATE TABLE IF NOT EXISTS published_manifests (
                manifest_id TEXT PRIMARY KEY,
                dataset_id TEXT NOT NULL,
                generation INTEGER NOT NULL,
                observed_at TEXT NOT NULL,
                record_count INTEGER NOT NULL,
                revision_event_count INTEGER NOT NULL,
                source_coverage_start TEXT,
                source_coverage_end TEXT,
                reconciliation_status TEXT NOT NULL,
                storage_footprint_bytes INTEGER NOT NULL,
                schema_version TEXT NOT NULL,
                checksum TEXT NOT NULL,
                published_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS data_quality_incidents (
                incident_id TEXT PRIMARY KEY,
                dataset_id TEXT NOT NULL,
                run_id TEXT,
                record_id TEXT,
                rule_name TEXT NOT NULL,
                severity TEXT NOT NULL,
                description TEXT NOT NULL,
                raw_payload TEXT,
                detected_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS missing_tracker (
                record_id TEXT PRIMARY KEY,
                consecutive_absent_scans INTEGER NOT NULL DEFAULT 1,
                first_missing_at TEXT NOT NULL,
                last_missing_at TEXT NOT NULL,
                status TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS locks (
                lock_name TEXT PRIMARY KEY,
                owner_id TEXT NOT NULL,
                acquired_at TEXT NOT NULL
            );",
        )
        .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    pub fn get_checkpoint(
        &self,
        dataset_id: &str,
    ) -> Result<Option<(Option<DateTime<Utc>>, Option<String>)>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT high_water_mark, last_record_id FROM checkpoints WHERE dataset_id = ?1",
            )
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        let mut rows = stmt
            .query(params![dataset_id])
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        if let Some(row) = rows
            .next()
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?
        {
            let hwm_str: Option<String> = row.get(0).ok();
            let last_id: Option<String> = row.get(1).ok();
            let hwm = hwm_str.and_then(|s| {
                DateTime::parse_from_rfc3339(&s)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
            });
            Ok(Some((hwm, last_id)))
        } else {
            Ok(None)
        }
    }

    pub fn save_checkpoint(
        &self,
        dataset_id: &str,
        high_water_mark: Option<DateTime<Utc>>,
        last_id: Option<&str>,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now().to_rfc3339();
        let hwm_str = high_water_mark.map(|dt| dt.to_rfc3339());
        conn.execute(
            "INSERT INTO checkpoints (dataset_id, high_water_mark, last_record_id, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(dataset_id) DO UPDATE SET
                high_water_mark = excluded.high_water_mark,
                last_record_id = excluded.last_record_id,
                updated_at = excluded.updated_at",
            params![dataset_id, hwm_str, last_id, now],
        )
        .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    pub fn save_sync_run(&self, run: &SyncRun) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO sync_runs (
                run_id, dataset_id, run_type, status, started_at, completed_at, duration_ms,
                high_water_mark_before, high_water_mark_after, records_retrieved, records_accepted,
                records_rejected, records_added, records_modified, metadata_updates, records_unchanged,
                bytes_downloaded, api_requests, retry_count, error_message
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20)
            ON CONFLICT(run_id) DO UPDATE SET
                status = excluded.status,
                completed_at = excluded.completed_at,
                duration_ms = excluded.duration_ms,
                high_water_mark_after = excluded.high_water_mark_after,
                records_retrieved = excluded.records_retrieved,
                records_accepted = excluded.records_accepted,
                records_rejected = excluded.records_rejected,
                records_added = excluded.records_added,
                records_modified = excluded.records_modified,
                metadata_updates = excluded.metadata_updates,
                records_unchanged = excluded.records_unchanged,
                bytes_downloaded = excluded.bytes_downloaded,
                api_requests = excluded.api_requests,
                retry_count = excluded.retry_count,
                error_message = excluded.error_message",
            params![
                run.run_id.to_string(),
                run.dataset_id,
                run.run_type.as_str(),
                run.status.as_str(),
                run.started_at.to_rfc3339(),
                run.completed_at.map(|dt| dt.to_rfc3339()),
                run.duration_ms,
                run.high_water_mark_before.map(|dt| dt.to_rfc3339()),
                run.high_water_mark_after.map(|dt| dt.to_rfc3339()),
                run.records_retrieved as i64,
                run.records_accepted as i64,
                run.records_rejected as i64,
                run.records_added as i64,
                run.records_modified as i64,
                run.metadata_updates as i64,
                run.records_unchanged as i64,
                run.bytes_downloaded as i64,
                run.api_requests as i64,
                run.retry_count as i64,
                run.error_message,
            ],
        )
        .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    pub fn list_sync_runs(&self, dataset_id: &str, limit: usize) -> Result<Vec<SyncRun>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT run_id, dataset_id, run_type, status, started_at, completed_at, duration_ms,
                        high_water_mark_before, high_water_mark_after, records_retrieved, records_accepted,
                        records_rejected, records_added, records_modified, metadata_updates, records_unchanged,
                        bytes_downloaded, api_requests, retry_count, error_message
                 FROM sync_runs WHERE dataset_id = ?1 ORDER BY started_at DESC LIMIT ?2",
            )
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        let rows = stmt
            .query_map(params![dataset_id, limit as i64], |row| {
                let run_id_str: String = row.get(0)?;
                let dataset_id: String = row.get(1)?;
                let run_type_str: String = row.get(2)?;
                let status_str: String = row.get(3)?;
                let started_at_str: String = row.get(4)?;
                let completed_at_str: Option<String> = row.get(5)?;
                let duration_ms: Option<i64> = row.get(6)?;
                let hwm_before_str: Option<String> = row.get(7)?;
                let hwm_after_str: Option<String> = row.get(8)?;

                let run_type = match run_type_str.as_str() {
                    "BOOTSTRAP" => SyncRunType::Bootstrap,
                    "RECONCILIATION" => SyncRunType::Reconciliation,
                    "DEMO_SIMULATION" => SyncRunType::DemoSimulation,
                    _ => SyncRunType::Incremental,
                };

                let status = match status_str.as_str() {
                    "QUEUED" => RunStatus::Queued,
                    "RUNNING" => RunStatus::Running,
                    "COMPLETED_WITH_WARNINGS" => RunStatus::CompletedWithWarnings,
                    "FAILED" => RunStatus::Failed,
                    "INTERRUPTED" => RunStatus::Interrupted,
                    _ => RunStatus::Completed,
                };

                let rec_ret: i64 = row.get(9)?;
                let rec_acc: i64 = row.get(10)?;
                let rec_rej: i64 = row.get(11)?;
                let rec_add: i64 = row.get(12)?;
                let rec_mod: i64 = row.get(13)?;
                let meta_up: i64 = row.get(14)?;
                let rec_unc: i64 = row.get(15)?;
                let bytes_d: i64 = row.get(16)?;
                let api_req: i64 = row.get(17)?;
                let retries: i64 = row.get(18)?;

                Ok(SyncRun {
                    run_id: Uuid::parse_str(&run_id_str).unwrap_or_default(),
                    dataset_id,
                    run_type,
                    status,
                    started_at: DateTime::parse_from_rfc3339(&started_at_str)
                        .unwrap()
                        .with_timezone(&Utc),
                    completed_at: completed_at_str.and_then(|s| {
                        DateTime::parse_from_rfc3339(&s)
                            .ok()
                            .map(|d| d.with_timezone(&Utc))
                    }),
                    duration_ms,
                    high_water_mark_before: hwm_before_str.and_then(|s| {
                        DateTime::parse_from_rfc3339(&s)
                            .ok()
                            .map(|d| d.with_timezone(&Utc))
                    }),
                    high_water_mark_after: hwm_after_str.and_then(|s| {
                        DateTime::parse_from_rfc3339(&s)
                            .ok()
                            .map(|d| d.with_timezone(&Utc))
                    }),
                    records_retrieved: rec_ret as u64,
                    records_accepted: rec_acc as u64,
                    records_rejected: rec_rej as u64,
                    records_added: rec_add as u64,
                    records_modified: rec_mod as u64,
                    metadata_updates: meta_up as u64,
                    records_unchanged: rec_unc as u64,
                    bytes_downloaded: bytes_d as u64,
                    api_requests: api_req as u64,
                    retry_count: retries as u64,
                    error_message: row.get(19)?,
                })
            })
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        let mut runs = Vec::new();
        for r in rows {
            runs.push(r.map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?);
        }
        Ok(runs)
    }

    pub fn save_reconciliation_run(&self, run: &ReconciliationRun) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO reconciliation_runs (
                run_id, dataset_id, scope, partition_key, status, started_at, completed_at,
                records_examined, missing_candidates_detected, missing_confirmed_detected,
                reappeared_records_detected, silent_modifications_detected, coverage_ratio, error_message
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
            ON CONFLICT(run_id) DO UPDATE SET
                status = excluded.status,
                completed_at = excluded.completed_at,
                records_examined = excluded.records_examined,
                missing_candidates_detected = excluded.missing_candidates_detected,
                missing_confirmed_detected = excluded.missing_confirmed_detected,
                reappeared_records_detected = excluded.reappeared_records_detected,
                silent_modifications_detected = excluded.silent_modifications_detected,
                coverage_ratio = excluded.coverage_ratio,
                error_message = excluded.error_message",
            params![
                run.run_id.to_string(),
                run.dataset_id,
                run.scope.as_str(),
                run.partition_key,
                run.status.as_str(),
                run.started_at.to_rfc3339(),
                run.completed_at.map(|dt| dt.to_rfc3339()),
                run.records_examined as i64,
                run.missing_candidates_detected as i64,
                run.missing_confirmed_detected as i64,
                run.reappeared_records_detected as i64,
                run.silent_modifications_detected as i64,
                run.coverage_ratio,
                run.error_message,
            ],
        )
        .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    pub fn list_reconciliation_runs(
        &self,
        dataset_id: &str,
        limit: usize,
    ) -> Result<Vec<ReconciliationRun>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT run_id, dataset_id, scope, partition_key, status, started_at, completed_at,
                        records_examined, missing_candidates_detected, missing_confirmed_detected,
                        reappeared_records_detected, silent_modifications_detected, coverage_ratio, error_message
                 FROM reconciliation_runs WHERE dataset_id = ?1 ORDER BY started_at DESC LIMIT ?2",
            )
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        let rows = stmt
            .query_map(params![dataset_id, limit as i64], |row| {
                let run_id_str: String = row.get(0)?;
                let dataset_id: String = row.get(1)?;
                let scope_str: String = row.get(2)?;
                let partition_key: Option<String> = row.get(3)?;
                let status_str: String = row.get(4)?;
                let started_at_str: String = row.get(5)?;
                let completed_at_str: Option<String> = row.get(6)?;

                let scope = match scope_str.as_str() {
                    "IDENTITIES" => ReconciliationScope::Identities,
                    "CONTENT" => ReconciliationScope::Content,
                    "PARTITION" => ReconciliationScope::Partition,
                    _ => ReconciliationScope::Full,
                };

                let status = match status_str.as_str() {
                    "QUEUED" => RunStatus::Queued,
                    "RUNNING" => RunStatus::Running,
                    "COMPLETED_WITH_WARNINGS" => RunStatus::CompletedWithWarnings,
                    "FAILED" => RunStatus::Failed,
                    "INTERRUPTED" => RunStatus::Interrupted,
                    _ => RunStatus::Completed,
                };

                let rec_ex: i64 = row.get(7)?;
                let miss_cand: i64 = row.get(8)?;
                let miss_conf: i64 = row.get(9)?;
                let reap: i64 = row.get(10)?;
                let silent_mod: i64 = row.get(11)?;

                Ok(ReconciliationRun {
                    run_id: Uuid::parse_str(&run_id_str).unwrap_or_default(),
                    dataset_id,
                    scope,
                    partition_key,
                    status,
                    started_at: DateTime::parse_from_rfc3339(&started_at_str)
                        .unwrap()
                        .with_timezone(&Utc),
                    completed_at: completed_at_str.and_then(|s| {
                        DateTime::parse_from_rfc3339(&s)
                            .ok()
                            .map(|d| d.with_timezone(&Utc))
                    }),
                    records_examined: rec_ex as u64,
                    missing_candidates_detected: miss_cand as u64,
                    missing_confirmed_detected: miss_conf as u64,
                    reappeared_records_detected: reap as u64,
                    silent_modifications_detected: silent_mod as u64,
                    coverage_ratio: row.get(12)?,
                    error_message: row.get(13)?,
                })
            })
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        let mut runs = Vec::new();
        for r in rows {
            runs.push(r.map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?);
        }
        Ok(runs)
    }

    pub fn save_published_manifest(&self, manifest: &SnapshotManifest) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO published_manifests (
                manifest_id, dataset_id, generation, observed_at, record_count, revision_event_count,
                source_coverage_start, source_coverage_end, reconciliation_status, storage_footprint_bytes,
                schema_version, checksum, published_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                manifest.manifest_id.to_string(),
                manifest.dataset_id,
                manifest.generation,
                manifest.observed_at.to_rfc3339(),
                manifest.record_count as i64,
                manifest.revision_event_count as i64,
                manifest.source_coverage_start.map(|d| d.to_rfc3339()),
                manifest.source_coverage_end.map(|d| d.to_rfc3339()),
                manifest.reconciliation_status,
                manifest.storage_footprint_bytes as i64,
                manifest.schema_version,
                manifest.checksum,
                manifest.published_at.to_rfc3339(),
            ],
        )
        .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    pub fn get_latest_manifest(&self, dataset_id: &str) -> Result<Option<SnapshotManifest>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT manifest_id, dataset_id, generation, observed_at, record_count, revision_event_count,
                        source_coverage_start, source_coverage_end, reconciliation_status, storage_footprint_bytes,
                        schema_version, checksum, published_at
                 FROM published_manifests WHERE dataset_id = ?1 ORDER BY generation DESC LIMIT 1",
            )
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        let mut rows = stmt
            .query(params![dataset_id])
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        if let Some(row) = rows
            .next()
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?
        {
            let manifest_id_str: String = row.get(0).unwrap();
            let dataset_id: String = row.get(1).unwrap();
            let generation: i64 = row.get(2).unwrap();
            let observed_at_str: String = row.get(3).unwrap();
            let record_count_i: i64 = row.get(4).unwrap();
            let revision_event_count_i: i64 = row.get(5).unwrap();
            let cov_start_str: Option<String> = row.get(6).unwrap();
            let cov_end_str: Option<String> = row.get(7).unwrap();
            let reconciliation_status: String = row.get(8).unwrap();
            let storage_footprint_bytes_i: i64 = row.get(9).unwrap();
            let schema_version: String = row.get(10).unwrap();
            let checksum: String = row.get(11).unwrap();
            let published_at_str: String = row.get(12).unwrap();

            Ok(Some(SnapshotManifest {
                manifest_id: Uuid::parse_str(&manifest_id_str).unwrap(),
                dataset_id,
                generation,
                observed_at: DateTime::parse_from_rfc3339(&observed_at_str)
                    .unwrap()
                    .with_timezone(&Utc),
                record_count: record_count_i as u64,
                revision_event_count: revision_event_count_i as u64,
                source_coverage_start: cov_start_str.and_then(|s| {
                    DateTime::parse_from_rfc3339(&s)
                        .ok()
                        .map(|d| d.with_timezone(&Utc))
                }),
                source_coverage_end: cov_end_str.and_then(|s| {
                    DateTime::parse_from_rfc3339(&s)
                        .ok()
                        .map(|d| d.with_timezone(&Utc))
                }),
                reconciliation_status,
                storage_footprint_bytes: storage_footprint_bytes_i as u64,
                schema_version,
                checksum,
                published_at: DateTime::parse_from_rfc3339(&published_at_str)
                    .unwrap()
                    .with_timezone(&Utc),
            }))
        } else {
            Ok(None)
        }
    }

    pub fn list_manifests(&self, dataset_id: &str) -> Result<Vec<SnapshotManifest>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT manifest_id, dataset_id, generation, observed_at, record_count, revision_event_count,
                        source_coverage_start, source_coverage_end, reconciliation_status, storage_footprint_bytes,
                        schema_version, checksum, published_at
                 FROM published_manifests WHERE dataset_id = ?1 ORDER BY generation DESC",
            )
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        let rows = stmt
            .query_map(params![dataset_id], |row| {
                let manifest_id_str: String = row.get(0)?;
                let dataset_id: String = row.get(1)?;
                let generation: i64 = row.get(2)?;
                let observed_at_str: String = row.get(3)?;
                let record_count_i: i64 = row.get(4)?;
                let revision_event_count_i: i64 = row.get(5)?;
                let cov_start_str: Option<String> = row.get(6)?;
                let cov_end_str: Option<String> = row.get(7)?;
                let reconciliation_status: String = row.get(8)?;
                let storage_footprint_bytes_i: i64 = row.get(9)?;
                let schema_version: String = row.get(10)?;
                let checksum: String = row.get(11)?;
                let published_at_str: String = row.get(12)?;

                Ok(SnapshotManifest {
                    manifest_id: Uuid::parse_str(&manifest_id_str).unwrap(),
                    dataset_id,
                    generation,
                    observed_at: DateTime::parse_from_rfc3339(&observed_at_str)
                        .unwrap()
                        .with_timezone(&Utc),
                    record_count: record_count_i as u64,
                    revision_event_count: revision_event_count_i as u64,
                    source_coverage_start: cov_start_str.and_then(|s| {
                        DateTime::parse_from_rfc3339(&s)
                            .ok()
                            .map(|d| d.with_timezone(&Utc))
                    }),
                    source_coverage_end: cov_end_str.and_then(|s| {
                        DateTime::parse_from_rfc3339(&s)
                            .ok()
                            .map(|d| d.with_timezone(&Utc))
                    }),
                    reconciliation_status,
                    storage_footprint_bytes: storage_footprint_bytes_i as u64,
                    schema_version,
                    checksum,
                    published_at: DateTime::parse_from_rfc3339(&published_at_str)
                        .unwrap()
                        .with_timezone(&Utc),
                })
            })
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        let mut manifests = Vec::new();
        for m in rows {
            manifests.push(m.map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?);
        }
        Ok(manifests)
    }

    pub fn save_data_quality_incident(&self, incident: &DataQualityIncident) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO data_quality_incidents (
                incident_id, dataset_id, run_id, record_id, rule_name, severity, description, raw_payload, detected_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                incident.incident_id.to_string(),
                incident.dataset_id,
                incident.run_id.map(|u| u.to_string()),
                incident.record_id,
                incident.rule_name,
                incident.severity,
                incident.description,
                incident.raw_payload,
                incident.detected_at.to_rfc3339(),
            ],
        )
        .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    pub fn list_data_quality_incidents(
        &self,
        dataset_id: &str,
        limit: usize,
    ) -> Result<Vec<DataQualityIncident>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT incident_id, dataset_id, run_id, record_id, rule_name, severity, description, raw_payload, detected_at
                 FROM data_quality_incidents WHERE dataset_id = ?1 ORDER BY detected_at DESC LIMIT ?2",
            )
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        let rows = stmt
            .query_map(params![dataset_id, limit as i64], |row| {
                let incident_id_str: String = row.get(0)?;
                let dataset_id: String = row.get(1)?;
                let run_id_str: Option<String> = row.get(2)?;
                let record_id: Option<String> = row.get(3)?;
                let rule_name: String = row.get(4)?;
                let severity: String = row.get(5)?;
                let description: String = row.get(6)?;
                let raw_payload: Option<String> = row.get(7)?;
                let detected_at_str: String = row.get(8)?;

                Ok(DataQualityIncident {
                    incident_id: Uuid::parse_str(&incident_id_str).unwrap(),
                    dataset_id,
                    run_id: run_id_str.and_then(|s| Uuid::parse_str(&s).ok()),
                    record_id,
                    rule_name,
                    severity,
                    description,
                    raw_payload,
                    detected_at: DateTime::parse_from_rfc3339(&detected_at_str)
                        .unwrap()
                        .with_timezone(&Utc),
                })
            })
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        let mut incidents = Vec::new();
        for inc in rows {
            incidents.push(inc.map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?);
        }
        Ok(incidents)
    }

    pub fn record_missing_candidate(
        &self,
        record_id: &str,
        observed_at: DateTime<Utc>,
    ) -> Result<u32> {
        let conn = self.conn.lock().unwrap();
        let obs_str = observed_at.to_rfc3339();

        let mut stmt = conn
            .prepare("SELECT consecutive_absent_scans FROM missing_tracker WHERE record_id = ?1")
            .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        let existing: Option<u32> = stmt.query_row(params![record_id], |row| row.get(0)).ok();

        let new_count = existing.unwrap_or(0) + 1;
        let status = if new_count >= 2 {
            "CONFIRMED"
        } else {
            "CANDIDATE"
        };

        conn.execute(
            "INSERT INTO missing_tracker (record_id, consecutive_absent_scans, first_missing_at, last_missing_at, status)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(record_id) DO UPDATE SET
                consecutive_absent_scans = ?2,
                last_missing_at = ?4,
                status = ?5",
            params![record_id, new_count, obs_str, obs_str, status],
        )
        .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;

        Ok(new_count)
    }

    pub fn clear_missing_record(&self, record_id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "DELETE FROM missing_tracker WHERE record_id = ?1",
            params![record_id],
        )
        .map_err(|e| ObservatoryError::DatabaseError(e.to_string()))?;
        Ok(())
    }
}
