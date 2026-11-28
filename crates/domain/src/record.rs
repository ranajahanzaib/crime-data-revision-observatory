//! Crime record domain models: raw source representation and canonical normalized representation.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Raw Crime Record as received directly from the Socrata City of Chicago API.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct SourceCrimeRecord {
    pub id: String,
    #[serde(default)]
    pub case_number: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default)]
    pub block: Option<String>,
    #[serde(default)]
    pub iucr: Option<String>,
    #[serde(default)]
    pub primary_type: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub location_description: Option<String>,
    #[serde(default)]
    pub arrest: Option<serde_json::Value>,
    #[serde(default)]
    pub domestic: Option<serde_json::Value>,
    #[serde(default)]
    pub beat: Option<String>,
    #[serde(default)]
    pub district: Option<String>,
    #[serde(default)]
    pub ward: Option<serde_json::Value>,
    #[serde(default)]
    pub community_area: Option<serde_json::Value>,
    #[serde(default)]
    pub fbi_code: Option<String>,
    #[serde(default)]
    pub x_coordinate: Option<serde_json::Value>,
    #[serde(default)]
    pub y_coordinate: Option<serde_json::Value>,
    #[serde(default)]
    pub year: Option<serde_json::Value>,
    #[serde(default)]
    pub updated_on: Option<String>,
    #[serde(default)]
    pub latitude: Option<serde_json::Value>,
    #[serde(default)]
    pub longitude: Option<serde_json::Value>,
    #[serde(default)]
    pub location: Option<serde_json::Value>,
}

/// Structured location coordinates.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct GeoLocation {
    pub latitude: f64,
    pub longitude: f64,
}

/// Canonical Normalized Crime Record.
///
/// Guaranteed deterministic formatting, exact types, and canonical null representations.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct NormalizedCrimeRecord {
    pub id: String,
    pub case_number: Option<String>,
    pub incident_date: DateTime<Utc>,
    pub block: String,
    pub iucr: String,
    pub primary_type: String,
    pub description: String,
    pub location_description: Option<String>,
    pub arrest: bool,
    pub domestic: bool,
    pub beat: Option<String>,
    pub district: Option<String>,
    pub ward: Option<i32>,
    pub community_area: Option<i32>,
    pub fbi_code: Option<String>,
    pub x_coordinate: Option<f64>,
    pub y_coordinate: Option<f64>,
    pub incident_year: i32,
    pub source_updated_at: DateTime<Utc>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

/// Record presence status in the historical observatory ledger.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RecordPresenceStatus {
    Present,
    MissingCandidate,
    MissingConfirmed,
    Reappeared,
}

impl RecordPresenceStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Present => "PRESENT",
            Self::MissingCandidate => "MISSING_CANDIDATE",
            Self::MissingConfirmed => "MISSING_CONFIRMED",
            Self::Reappeared => "REAPPEARED",
        }
    }
}

/// An observed historical version of a record.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct ObservedRecordVersion {
    pub record_id: String,
    pub version_id: uuid::Uuid,
    pub version_sequence: i64,
    pub payload_hash: String,
    pub full_hash: String,
    pub first_observed_at: DateTime<Utc>,
    pub last_observed_at: DateTime<Utc>,
    pub observed_valid_from: DateTime<Utc>,
    pub observed_valid_to: Option<DateTime<Utc>>,
    pub source_updated_at: DateTime<Utc>,
    pub presence_status: RecordPresenceStatus,
    pub sync_run_id: uuid::Uuid,
    pub schema_version: String,
    pub normalized_payload: NormalizedCrimeRecord,
}
