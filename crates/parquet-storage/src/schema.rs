//! Arrow schemas for Parquet serialization.

use arrow::datatypes::{DataType, Field, Schema, TimeUnit};
use std::sync::Arc;

pub fn revision_events_schema() -> Arc<Schema> {
    Arc::new(Schema::new(vec![
        Field::new("event_id", DataType::Utf8, false),
        Field::new("dataset_id", DataType::Utf8, false),
        Field::new("record_id", DataType::Utf8, false),
        Field::new("event_type", DataType::Utf8, false),
        Field::new("event_sequence", DataType::Int64, false),
        Field::new("sync_run_id", DataType::Utf8, false),
        Field::new("previous_version_id", DataType::Utf8, true),
        Field::new("current_version_id", DataType::Utf8, false),
        Field::new("previous_payload_hash", DataType::Utf8, true),
        Field::new("current_payload_hash", DataType::Utf8, false),
        Field::new(
            "source_updated_at_before",
            DataType::Timestamp(TimeUnit::Microsecond, Some("UTC".into())),
            true,
        ),
        Field::new(
            "source_updated_at_after",
            DataType::Timestamp(TimeUnit::Microsecond, Some("UTC".into())),
            false,
        ),
        Field::new(
            "detected_at",
            DataType::Timestamp(TimeUnit::Microsecond, Some("UTC".into())),
            false,
        ),
        Field::new(
            "observed_at",
            DataType::Timestamp(TimeUnit::Microsecond, Some("UTC".into())),
            false,
        ),
        Field::new(
            "incident_date",
            DataType::Timestamp(TimeUnit::Microsecond, Some("UTC".into())),
            true,
        ),
        Field::new("changed_field_count", DataType::UInt64, false),
        Field::new("revision_categories", DataType::Utf8, false),
        Field::new("schema_version", DataType::Utf8, false),
        Field::new("confidence_status", DataType::Utf8, false),
    ]))
}

pub fn field_differences_schema() -> Arc<Schema> {
    Arc::new(Schema::new(vec![
        Field::new("event_id", DataType::Utf8, false),
        Field::new("record_id", DataType::Utf8, false),
        Field::new("field_name", DataType::Utf8, false),
        Field::new("field_type", DataType::Utf8, false),
        Field::new("old_value", DataType::Utf8, true),
        Field::new("new_value", DataType::Utf8, true),
        Field::new("change_type", DataType::Utf8, false),
        Field::new(
            "observed_at",
            DataType::Timestamp(TimeUnit::Microsecond, Some("UTC".into())),
            false,
        ),
    ]))
}

pub fn record_versions_schema() -> Arc<Schema> {
    Arc::new(Schema::new(vec![
        Field::new("record_id", DataType::Utf8, false),
        Field::new("version_id", DataType::Utf8, false),
        Field::new("version_sequence", DataType::Int64, false),
        Field::new("payload_hash", DataType::Utf8, false),
        Field::new("full_hash", DataType::Utf8, false),
        Field::new(
            "first_observed_at",
            DataType::Timestamp(TimeUnit::Microsecond, Some("UTC".into())),
            false,
        ),
        Field::new(
            "last_observed_at",
            DataType::Timestamp(TimeUnit::Microsecond, Some("UTC".into())),
            false,
        ),
        Field::new(
            "observed_valid_from",
            DataType::Timestamp(TimeUnit::Microsecond, Some("UTC".into())),
            false,
        ),
        Field::new(
            "observed_valid_to",
            DataType::Timestamp(TimeUnit::Microsecond, Some("UTC".into())),
            true,
        ),
        Field::new(
            "source_updated_at",
            DataType::Timestamp(TimeUnit::Microsecond, Some("UTC".into())),
            false,
        ),
        Field::new("presence_status", DataType::Utf8, false),
        Field::new("sync_run_id", DataType::Utf8, false),
        Field::new("case_number", DataType::Utf8, true),
        Field::new(
            "incident_date",
            DataType::Timestamp(TimeUnit::Microsecond, Some("UTC".into())),
            false,
        ),
        Field::new("block", DataType::Utf8, false),
        Field::new("iucr", DataType::Utf8, false),
        Field::new("primary_type", DataType::Utf8, false),
        Field::new("description", DataType::Utf8, false),
        Field::new("location_description", DataType::Utf8, true),
        Field::new("arrest", DataType::Boolean, false),
        Field::new("domestic", DataType::Boolean, false),
        Field::new("beat", DataType::Utf8, true),
        Field::new("district", DataType::Utf8, true),
        Field::new("ward", DataType::Int32, true),
        Field::new("community_area", DataType::Int32, true),
        Field::new("fbi_code", DataType::Utf8, true),
        Field::new("x_coordinate", DataType::Float64, true),
        Field::new("y_coordinate", DataType::Float64, true),
        Field::new("incident_year", DataType::Int32, false),
        Field::new("latitude", DataType::Float64, true),
        Field::new("longitude", DataType::Float64, true),
    ]))
}
