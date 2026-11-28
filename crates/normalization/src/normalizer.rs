//! Canonical normalization for raw crime records.

use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use domain::{NormalizedCrimeRecord, ObservatoryError, Result, SourceCrimeRecord};

/// Normalization algorithm version.
pub const NORMALIZATION_VERSION: &str = "v1.0.0";

/// Normalizes a raw source crime record into a canonical normalized representation.
pub fn normalize_record(raw: &SourceCrimeRecord) -> Result<NormalizedCrimeRecord> {
    if raw.id.trim().is_empty() {
        return Err(ObservatoryError::NormalizationError(
            "Record ID is empty".to_string(),
        ));
    }

    let id = raw.id.trim().to_string();
    let case_number = raw.case_number.as_deref().and_then(clean_optional_string);

    let incident_date = parse_source_datetime(raw.date.as_deref()).ok_or_else(|| {
        ObservatoryError::NormalizationError(format!("Invalid incident date for record {id}"))
    })?;

    let block = raw
        .block
        .as_deref()
        .map(clean_string)
        .unwrap_or_else(|| "UNKNOWN".to_string());
    let iucr = raw
        .iucr
        .as_deref()
        .map(normalize_iucr)
        .unwrap_or_else(|| "0000".to_string());
    let primary_type = raw
        .primary_type
        .as_deref()
        .map(clean_string)
        .unwrap_or_else(|| "NON-CRIMINAL".to_string());
    let description = raw
        .description
        .as_deref()
        .map(clean_string)
        .unwrap_or_else(|| "".to_string());
    let location_description = raw
        .location_description
        .as_deref()
        .and_then(clean_optional_string);

    let arrest = parse_boolean_value(&raw.arrest).unwrap_or(false);
    let domestic = parse_boolean_value(&raw.domestic).unwrap_or(false);

    let beat = raw.beat.as_deref().and_then(clean_optional_string);
    let district = raw.district.as_deref().and_then(clean_optional_string);
    let ward = parse_integer_value(&raw.ward);
    let community_area = parse_integer_value(&raw.community_area);
    let fbi_code = raw.fbi_code.as_deref().and_then(clean_optional_string);

    let x_coordinate = parse_float_value(&raw.x_coordinate);
    let y_coordinate = parse_float_value(&raw.y_coordinate);
    let incident_year = parse_integer_value(&raw.year).unwrap_or_else(|| {
        incident_date
            .format("%Y")
            .to_string()
            .parse::<i32>()
            .unwrap_or(2001)
    });

    let source_updated_at =
        parse_source_datetime(raw.updated_on.as_deref()).unwrap_or(incident_date);

    let (latitude, longitude) = extract_lat_lon(raw);

    Ok(NormalizedCrimeRecord {
        id,
        case_number,
        incident_date,
        block,
        iucr,
        primary_type,
        description,
        location_description,
        arrest,
        domestic,
        beat,
        district,
        ward,
        community_area,
        fbi_code,
        x_coordinate,
        y_coordinate,
        incident_year,
        source_updated_at,
        latitude,
        longitude,
    })
}

/// Normalizes an IUCR code to a standard 4-character string (zero-padded on the left if 3 chars).
pub fn normalize_iucr(val: &str) -> String {
    let trimmed = val.trim();
    if trimmed.len() == 3 {
        format!("0{trimmed}")
    } else {
        trimmed.to_string()
    }
}

/// Cleans a non-optional string by trimming whitespace.
pub fn clean_string(val: &str) -> String {
    val.trim().to_string()
}

/// Cleans an optional string; returns None if string is empty or whitespace-only.
pub fn clean_optional_string(val: &str) -> Option<String> {
    let trimmed = val.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("null") {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Parses flexible boolean representations (bool, "true", "false", "Y", "N", 1, 0).
pub fn parse_boolean_value(val: &Option<serde_json::Value>) -> Option<bool> {
    match val {
        Some(serde_json::Value::Bool(b)) => Some(*b),
        Some(serde_json::Value::String(s)) => {
            let lower = s.trim().to_lowercase();
            match lower.as_str() {
                "true" | "t" | "y" | "yes" | "1" => Some(true),
                "false" | "f" | "n" | "no" | "0" => Some(false),
                _ => None,
            }
        }
        Some(serde_json::Value::Number(n)) => {
            if let Some(i) = n.as_i64() {
                match i {
                    1 => Some(true),
                    0 => Some(false),
                    _ => None,
                }
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Parses flexible integer values from numbers or strings.
pub fn parse_integer_value(val: &Option<serde_json::Value>) -> Option<i32> {
    match val {
        Some(serde_json::Value::Number(n)) => n.as_i64().map(|v| v as i32),
        Some(serde_json::Value::String(s)) => s.trim().parse::<i32>().ok(),
        _ => None,
    }
}

/// Parses flexible float values from numbers or strings.
pub fn parse_float_value(val: &Option<serde_json::Value>) -> Option<f64> {
    match val {
        Some(serde_json::Value::Number(n)) => n.as_f64(),
        Some(serde_json::Value::String(s)) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

/// Parses timestamps from various Chicago Socrata formats:
/// 1. ISO 8601: `2024-05-01T12:30:00.000` or with `Z`
/// 2. American format: `05/01/2024 12:30:00 PM`
/// 3. RFC3339: `2024-05-01T12:30:00Z`
pub fn parse_source_datetime(val: Option<&str>) -> Option<DateTime<Utc>> {
    let s = val?.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("null") {
        return None;
    }

    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Some(dt.with_timezone(&Utc));
    }

    // Formats without timezone assumed to be America/Chicago or UTC. We standardize to UTC.
    let formats = [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
        "%m/%d/%Y %I:%M:%S %p",
        "%m/%d/%Y %H:%M:%S",
        "%Y-%m-%d %H:%M:%S",
        "%m/%d/%Y",
        "%Y-%m-%d",
    ];

    for fmt in &formats {
        if let Ok(naive) = NaiveDateTime::parse_from_str(s, fmt) {
            return Some(Utc.from_utc_datetime(&naive));
        }
    }

    None
}

/// Extracts (latitude, longitude) from direct fields or nested location object.
fn extract_lat_lon(raw: &SourceCrimeRecord) -> (Option<f64>, Option<f64>) {
    let direct_lat = parse_float_value(&raw.latitude);
    let direct_lon = parse_float_value(&raw.longitude);

    if direct_lat.is_some() && direct_lon.is_some() {
        return (direct_lat, direct_lon);
    }

    // Check nested location object if present: e.g. {"latitude": "41.88", "longitude": "-87.62"}
    if let Some(serde_json::Value::Object(map)) = &raw.location {
        let lat = map
            .get("latitude")
            .and_then(|v| parse_float_value(&Some(v.clone())));
        let lon = map
            .get("longitude")
            .and_then(|v| parse_float_value(&Some(v.clone())));
        if lat.is_some() && lon.is_some() {
            return (lat, lon);
        }
    }

    (direct_lat, direct_lon)
}
