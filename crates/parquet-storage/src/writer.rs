//! Parquet serialization and atomic publication protocol.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use arrow::array::{
    ArrayRef, BooleanArray, Float64Array, Int32Array, Int64Array, StringArray,
    TimestampMicrosecondArray, UInt64Array,
};
use arrow::record_batch::RecordBatch;
use domain::{FieldDifference, ObservatoryError, ObservedRecordVersion, Result, RevisionEvent};
use parquet::arrow::ArrowWriter;
use parquet::basic::Compression;
use parquet::file::properties::WriterProperties;
use uuid::Uuid;

use crate::schema::{field_differences_schema, record_versions_schema, revision_events_schema};

#[derive(Clone)]
pub struct ParquetStorage {
    base_dir: PathBuf,
}

impl ParquetStorage {
    pub fn new(base_dir: impl AsRef<Path>) -> Result<Self> {
        let base_dir = base_dir.as_ref().to_path_buf();
        fs::create_dir_all(base_dir.join("staging"))?;
        fs::create_dir_all(base_dir.join("current"))?;
        fs::create_dir_all(base_dir.join("records"))?;
        fs::create_dir_all(base_dir.join("revisions"))?;
        fs::create_dir_all(base_dir.join("diffs"))?;

        Ok(Self { base_dir })
    }

    pub fn base_path(&self) -> &Path {
        &self.base_dir
    }

    /// Creates a staging directory for an atomic commit run.
    pub fn create_staging_dir(&self, run_id: Uuid) -> Result<PathBuf> {
        let staging_path = self.base_dir.join("staging").join(run_id.to_string());
        fs::create_dir_all(&staging_path)?;
        Ok(staging_path)
    }

    /// Writes revision events to a Parquet file with Zstandard compression.
    pub fn write_revision_events(&self, file_path: &Path, events: &[RevisionEvent]) -> Result<u64> {
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let schema = revision_events_schema();
        let batch = events_to_record_batch(events, &schema)?;

        let file = File::create(file_path)?;
        let props = WriterProperties::builder()
            .set_compression(Compression::ZSTD(Default::default()))
            .build();

        let mut writer = ArrowWriter::try_new(file, schema, Some(props))
            .map_err(|e| ObservatoryError::StorageError(e.to_string()))?;

        writer
            .write(&batch)
            .map_err(|e| ObservatoryError::StorageError(e.to_string()))?;
        writer
            .close()
            .map_err(|e| ObservatoryError::StorageError(e.to_string()))?;

        let metadata = fs::metadata(file_path)?;
        Ok(metadata.len())
    }

    /// Writes field differences to a Parquet file.
    pub fn write_field_differences(
        &self,
        file_path: &Path,
        diffs: &[FieldDifference],
    ) -> Result<u64> {
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let schema = field_differences_schema();
        let batch = diffs_to_record_batch(diffs, &schema)?;

        let file = File::create(file_path)?;
        let props = WriterProperties::builder()
            .set_compression(Compression::ZSTD(Default::default()))
            .build();

        let mut writer = ArrowWriter::try_new(file, schema, Some(props))
            .map_err(|e| ObservatoryError::StorageError(e.to_string()))?;

        writer
            .write(&batch)
            .map_err(|e| ObservatoryError::StorageError(e.to_string()))?;
        writer
            .close()
            .map_err(|e| ObservatoryError::StorageError(e.to_string()))?;

        let metadata = fs::metadata(file_path)?;
        Ok(metadata.len())
    }

    /// Writes record versions to a Parquet file.
    pub fn write_record_versions(
        &self,
        file_path: &Path,
        versions: &[ObservedRecordVersion],
    ) -> Result<u64> {
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let schema = record_versions_schema();
        let batch = versions_to_record_batch(versions, &schema)?;

        let file = File::create(file_path)?;
        let props = WriterProperties::builder()
            .set_compression(Compression::ZSTD(Default::default()))
            .build();

        let mut writer = ArrowWriter::try_new(file, schema, Some(props))
            .map_err(|e| ObservatoryError::StorageError(e.to_string()))?;

        writer
            .write(&batch)
            .map_err(|e| ObservatoryError::StorageError(e.to_string()))?;
        writer
            .close()
            .map_err(|e| ObservatoryError::StorageError(e.to_string()))?;

        let metadata = fs::metadata(file_path)?;
        Ok(metadata.len())
    }

    /// Atomically publishes files from staging to target directories.
    pub fn publish_staged_run(&self, run_id: Uuid) -> Result<String> {
        let staging_path = self.base_dir.join("staging").join(run_id.to_string());
        if !staging_path.exists() {
            return Err(ObservatoryError::StorageError(
                "Staging directory not found".into(),
            ));
        }

        let mut hasher = blake3::Hasher::new();

        // Process all staged files
        for entry in fs::read_dir(&staging_path)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                let bytes = fs::read(&path)?;
                hasher.update(&bytes);

                let file_name = path.file_name().unwrap();
                let target_dir = if file_name.to_str().unwrap().starts_with("rev-") {
                    self.base_dir.join("revisions")
                } else if file_name.to_str().unwrap().starts_with("diff-") {
                    self.base_dir.join("diffs")
                } else if file_name.to_str().unwrap().starts_with("current-") {
                    self.base_dir.join("current")
                } else {
                    self.base_dir.join("records")
                };

                fs::create_dir_all(&target_dir)?;
                let dest = target_dir.join(file_name);
                fs::rename(&path, &dest)?;
            }
        }

        // Clean up staging directory
        let _ = fs::remove_dir_all(&staging_path);

        let checksum = hasher.finalize().to_hex().to_string();
        Ok(checksum)
    }

    /// Cleans up any orphaned staging directories.
    pub fn cleanup_orphaned_staging(&self) -> Result<usize> {
        let staging = self.base_dir.join("staging");
        let mut count = 0;
        if staging.exists() {
            for entry in fs::read_dir(&staging)? {
                let entry = entry?;
                if entry.path().is_dir() {
                    let _ = fs::remove_dir_all(entry.path());
                    count += 1;
                }
            }
        }
        Ok(count)
    }
}

fn events_to_record_batch(
    events: &[RevisionEvent],
    schema: &Arc<arrow::datatypes::Schema>,
) -> Result<RecordBatch> {
    let mut event_ids = Vec::with_capacity(events.len());
    let mut dataset_ids = Vec::with_capacity(events.len());
    let mut record_ids = Vec::with_capacity(events.len());
    let mut event_types = Vec::with_capacity(events.len());
    let mut event_sequences = Vec::with_capacity(events.len());
    let mut sync_run_ids = Vec::with_capacity(events.len());
    let mut prev_version_ids: Vec<Option<String>> = Vec::with_capacity(events.len());
    let mut cur_version_ids = Vec::with_capacity(events.len());
    let mut prev_payload_hashes: Vec<Option<String>> = Vec::with_capacity(events.len());
    let mut cur_payload_hashes = Vec::with_capacity(events.len());
    let mut src_updated_befores: Vec<Option<i64>> = Vec::with_capacity(events.len());
    let mut src_updated_afters = Vec::with_capacity(events.len());
    let mut detected_ats = Vec::with_capacity(events.len());
    let mut observed_ats = Vec::with_capacity(events.len());
    let mut incident_dates: Vec<Option<i64>> = Vec::with_capacity(events.len());
    let mut changed_field_counts = Vec::with_capacity(events.len());
    let mut revision_categories = Vec::with_capacity(events.len());
    let mut schema_versions = Vec::with_capacity(events.len());
    let mut confidence_statuses = Vec::with_capacity(events.len());

    for ev in events {
        event_ids.push(ev.event_id.to_string());
        dataset_ids.push(ev.dataset_id.clone());
        record_ids.push(ev.record_id.clone());
        event_types.push(ev.event_type.as_str());
        event_sequences.push(ev.event_sequence);
        sync_run_ids.push(ev.sync_run_id.to_string());
        prev_version_ids.push(ev.previous_version_id.map(|u| u.to_string()));
        cur_version_ids.push(ev.current_version_id.to_string());
        prev_payload_hashes.push(ev.previous_payload_hash.clone());
        cur_payload_hashes.push(ev.current_payload_hash.clone());
        src_updated_befores.push(ev.source_updated_at_before.map(|dt| dt.timestamp_micros()));
        src_updated_afters.push(ev.source_updated_at_after.timestamp_micros());
        detected_ats.push(ev.detected_at.timestamp_micros());
        observed_ats.push(ev.observed_at.timestamp_micros());
        incident_dates.push(ev.incident_date.map(|dt| dt.timestamp_micros()));
        changed_field_counts.push(ev.changed_field_count as u64);
        let cats: Vec<&str> = ev.revision_categories.iter().map(|c| c.as_str()).collect();
        revision_categories.push(cats.join(","));
        schema_versions.push(ev.schema_version.clone());
        confidence_statuses.push(ev.confidence_status.as_str());
    }

    let arrays: Vec<ArrayRef> = vec![
        Arc::new(StringArray::from(event_ids)),
        Arc::new(StringArray::from(dataset_ids)),
        Arc::new(StringArray::from(record_ids)),
        Arc::new(StringArray::from(event_types)),
        Arc::new(Int64Array::from(event_sequences)),
        Arc::new(StringArray::from(sync_run_ids)),
        Arc::new(StringArray::from(prev_version_ids)),
        Arc::new(StringArray::from(cur_version_ids)),
        Arc::new(StringArray::from(prev_payload_hashes)),
        Arc::new(StringArray::from(cur_payload_hashes)),
        Arc::new(TimestampMicrosecondArray::from(src_updated_befores).with_timezone("UTC")),
        Arc::new(TimestampMicrosecondArray::from(src_updated_afters).with_timezone("UTC")),
        Arc::new(TimestampMicrosecondArray::from(detected_ats).with_timezone("UTC")),
        Arc::new(TimestampMicrosecondArray::from(observed_ats).with_timezone("UTC")),
        Arc::new(TimestampMicrosecondArray::from(incident_dates).with_timezone("UTC")),
        Arc::new(UInt64Array::from(changed_field_counts)),
        Arc::new(StringArray::from(revision_categories)),
        Arc::new(StringArray::from(schema_versions)),
        Arc::new(StringArray::from(confidence_statuses)),
    ];

    RecordBatch::try_new(schema.clone(), arrays)
        .map_err(|e| ObservatoryError::StorageError(e.to_string()))
}

fn diffs_to_record_batch(
    diffs: &[FieldDifference],
    schema: &Arc<arrow::datatypes::Schema>,
) -> Result<RecordBatch> {
    let mut event_ids = Vec::with_capacity(diffs.len());
    let mut record_ids = Vec::with_capacity(diffs.len());
    let mut field_names = Vec::with_capacity(diffs.len());
    let mut field_types = Vec::with_capacity(diffs.len());
    let mut old_values: Vec<Option<String>> = Vec::with_capacity(diffs.len());
    let mut new_values: Vec<Option<String>> = Vec::with_capacity(diffs.len());
    let mut change_types = Vec::with_capacity(diffs.len());
    let mut observed_ats = Vec::with_capacity(diffs.len());

    for d in diffs {
        event_ids.push(d.event_id.to_string());
        record_ids.push(d.record_id.clone());
        field_names.push(d.field_name.clone());
        field_types.push(d.field_type.clone());
        old_values.push(d.old_value.clone());
        new_values.push(d.new_value.clone());
        change_types.push(d.change_type.as_str());
        observed_ats.push(d.observed_at.timestamp_micros());
    }

    let arrays: Vec<ArrayRef> = vec![
        Arc::new(StringArray::from(event_ids)),
        Arc::new(StringArray::from(record_ids)),
        Arc::new(StringArray::from(field_names)),
        Arc::new(StringArray::from(field_types)),
        Arc::new(StringArray::from(old_values)),
        Arc::new(StringArray::from(new_values)),
        Arc::new(StringArray::from(change_types)),
        Arc::new(TimestampMicrosecondArray::from(observed_ats).with_timezone("UTC")),
    ];

    RecordBatch::try_new(schema.clone(), arrays)
        .map_err(|e| ObservatoryError::StorageError(e.to_string()))
}

fn versions_to_record_batch(
    versions: &[ObservedRecordVersion],
    schema: &Arc<arrow::datatypes::Schema>,
) -> Result<RecordBatch> {
    let mut record_ids = Vec::with_capacity(versions.len());
    let mut version_ids = Vec::with_capacity(versions.len());
    let mut version_seqs = Vec::with_capacity(versions.len());
    let mut payload_hashes = Vec::with_capacity(versions.len());
    let mut full_hashes = Vec::with_capacity(versions.len());
    let mut first_obs = Vec::with_capacity(versions.len());
    let mut last_obs = Vec::with_capacity(versions.len());
    let mut valid_froms = Vec::with_capacity(versions.len());
    let mut valid_tos: Vec<Option<i64>> = Vec::with_capacity(versions.len());
    let mut src_updateds = Vec::with_capacity(versions.len());
    let mut presence_statuses = Vec::with_capacity(versions.len());
    let mut sync_runs = Vec::with_capacity(versions.len());
    let mut case_numbers: Vec<Option<String>> = Vec::with_capacity(versions.len());
    let mut incident_dates = Vec::with_capacity(versions.len());
    let mut blocks = Vec::with_capacity(versions.len());
    let mut iucrs = Vec::with_capacity(versions.len());
    let mut primary_types = Vec::with_capacity(versions.len());
    let mut descriptions = Vec::with_capacity(versions.len());
    let mut loc_descriptions: Vec<Option<String>> = Vec::with_capacity(versions.len());
    let mut arrests = Vec::with_capacity(versions.len());
    let mut domestics = Vec::with_capacity(versions.len());
    let mut beats: Vec<Option<String>> = Vec::with_capacity(versions.len());
    let mut districts: Vec<Option<String>> = Vec::with_capacity(versions.len());
    let mut wards: Vec<Option<i32>> = Vec::with_capacity(versions.len());
    let mut community_areas: Vec<Option<i32>> = Vec::with_capacity(versions.len());
    let mut fbi_codes: Vec<Option<String>> = Vec::with_capacity(versions.len());
    let mut x_coords: Vec<Option<f64>> = Vec::with_capacity(versions.len());
    let mut y_coords: Vec<Option<f64>> = Vec::with_capacity(versions.len());
    let mut incident_years = Vec::with_capacity(versions.len());
    let mut latitudes: Vec<Option<f64>> = Vec::with_capacity(versions.len());
    let mut longitudes: Vec<Option<f64>> = Vec::with_capacity(versions.len());

    for v in versions {
        record_ids.push(v.record_id.clone());
        version_ids.push(v.version_id.to_string());
        version_seqs.push(v.version_sequence);
        payload_hashes.push(v.payload_hash.clone());
        full_hashes.push(v.full_hash.clone());
        first_obs.push(v.first_observed_at.timestamp_micros());
        last_obs.push(v.last_observed_at.timestamp_micros());
        valid_froms.push(v.observed_valid_from.timestamp_micros());
        valid_tos.push(v.observed_valid_to.map(|d| d.timestamp_micros()));
        src_updateds.push(v.source_updated_at.timestamp_micros());
        presence_statuses.push(v.presence_status.as_str());
        sync_runs.push(v.sync_run_id.to_string());

        let p = &v.normalized_payload;
        case_numbers.push(p.case_number.clone());
        incident_dates.push(p.incident_date.timestamp_micros());
        blocks.push(p.block.clone());
        iucrs.push(p.iucr.clone());
        primary_types.push(p.primary_type.clone());
        descriptions.push(p.description.clone());
        loc_descriptions.push(p.location_description.clone());
        arrests.push(p.arrest);
        domestics.push(p.domestic);
        beats.push(p.beat.clone());
        districts.push(p.district.clone());
        wards.push(p.ward);
        community_areas.push(p.community_area);
        fbi_codes.push(p.fbi_code.clone());
        x_coords.push(p.x_coordinate);
        y_coords.push(p.y_coordinate);
        incident_years.push(p.incident_year);
        latitudes.push(p.latitude);
        longitudes.push(p.longitude);
    }

    let arrays: Vec<ArrayRef> = vec![
        Arc::new(StringArray::from(record_ids)),
        Arc::new(StringArray::from(version_ids)),
        Arc::new(Int64Array::from(version_seqs)),
        Arc::new(StringArray::from(payload_hashes)),
        Arc::new(StringArray::from(full_hashes)),
        Arc::new(TimestampMicrosecondArray::from(first_obs).with_timezone("UTC")),
        Arc::new(TimestampMicrosecondArray::from(last_obs).with_timezone("UTC")),
        Arc::new(TimestampMicrosecondArray::from(valid_froms).with_timezone("UTC")),
        Arc::new(TimestampMicrosecondArray::from(valid_tos).with_timezone("UTC")),
        Arc::new(TimestampMicrosecondArray::from(src_updateds).with_timezone("UTC")),
        Arc::new(StringArray::from(presence_statuses)),
        Arc::new(StringArray::from(sync_runs)),
        Arc::new(StringArray::from(case_numbers)),
        Arc::new(TimestampMicrosecondArray::from(incident_dates).with_timezone("UTC")),
        Arc::new(StringArray::from(blocks)),
        Arc::new(StringArray::from(iucrs)),
        Arc::new(StringArray::from(primary_types)),
        Arc::new(StringArray::from(descriptions)),
        Arc::new(StringArray::from(loc_descriptions)),
        Arc::new(BooleanArray::from(arrests)),
        Arc::new(BooleanArray::from(domestics)),
        Arc::new(StringArray::from(beats)),
        Arc::new(StringArray::from(districts)),
        Arc::new(Int32Array::from(wards)),
        Arc::new(Int32Array::from(community_areas)),
        Arc::new(StringArray::from(fbi_codes)),
        Arc::new(Float64Array::from(x_coords)),
        Arc::new(Float64Array::from(y_coords)),
        Arc::new(Int32Array::from(incident_years)),
        Arc::new(Float64Array::from(latitudes)),
        Arc::new(Float64Array::from(longitudes)),
    ];

    RecordBatch::try_new(schema.clone(), arrays)
        .map_err(|e| ObservatoryError::StorageError(e.to_string()))
}
