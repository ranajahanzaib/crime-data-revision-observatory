//! Field-level difference computation and taxonomy categorization.

use chrono::{DateTime, Utc};
use domain::{ChangeType, FieldDifference, NormalizedCrimeRecord, RevisionCategory};
use uuid::Uuid;

/// Compares two normalized records and generates individual field differences and associated revision categories.
pub fn compute_field_differences(
    event_id: Uuid,
    observed_at: DateTime<Utc>,
    before: &NormalizedCrimeRecord,
    after: &NormalizedCrimeRecord,
) -> (Vec<FieldDifference>, Vec<RevisionCategory>) {
    let mut diffs = Vec::new();
    let mut categories = std::collections::HashSet::new();

    // 1. Classification fields
    if before.primary_type != after.primary_type {
        diffs.push(create_diff(
            event_id,
            &after.id,
            "primary_type",
            "string",
            Some(&before.primary_type),
            Some(&after.primary_type),
            ChangeType::Modified,
            observed_at,
        ));
        categories.insert(RevisionCategory::Classification);
    }
    if before.iucr != after.iucr {
        diffs.push(create_diff(
            event_id,
            &after.id,
            "iucr",
            "string",
            Some(&before.iucr),
            Some(&after.iucr),
            ChangeType::Modified,
            observed_at,
        ));
        categories.insert(RevisionCategory::Classification);
    }
    if before.description != after.description {
        diffs.push(create_diff(
            event_id,
            &after.id,
            "description",
            "string",
            Some(&before.description),
            Some(&after.description),
            ChangeType::Modified,
            observed_at,
        ));
        categories.insert(RevisionCategory::Classification);
    }
    if before.fbi_code != after.fbi_code {
        diffs.push(create_diff_opt(
            event_id,
            &after.id,
            "fbi_code",
            "string",
            before.fbi_code.as_deref(),
            after.fbi_code.as_deref(),
            observed_at,
        ));
        categories.insert(RevisionCategory::Classification);
    }

    // 2. Geographic fields
    if before.community_area != after.community_area {
        diffs.push(create_diff_opt(
            event_id,
            &after.id,
            "community_area",
            "integer",
            before.community_area.map(|v| v.to_string()).as_deref(),
            after.community_area.map(|v| v.to_string()).as_deref(),
            observed_at,
        ));
        categories.insert(RevisionCategory::Geographic);
    }
    if before.district != after.district {
        diffs.push(create_diff_opt(
            event_id,
            &after.id,
            "district",
            "string",
            before.district.as_deref(),
            after.district.as_deref(),
            observed_at,
        ));
        categories.insert(RevisionCategory::Geographic);
    }
    if before.ward != after.ward {
        diffs.push(create_diff_opt(
            event_id,
            &after.id,
            "ward",
            "integer",
            before.ward.map(|v| v.to_string()).as_deref(),
            after.ward.map(|v| v.to_string()).as_deref(),
            observed_at,
        ));
        categories.insert(RevisionCategory::Geographic);
    }
    if before.beat != after.beat {
        diffs.push(create_diff_opt(
            event_id,
            &after.id,
            "beat",
            "string",
            before.beat.as_deref(),
            after.beat.as_deref(),
            observed_at,
        ));
        categories.insert(RevisionCategory::Geographic);
    }
    if before.block != after.block {
        diffs.push(create_diff(
            event_id,
            &after.id,
            "block",
            "string",
            Some(&before.block),
            Some(&after.block),
            ChangeType::Modified,
            observed_at,
        ));
        categories.insert(RevisionCategory::Geographic);
    }
    if before.location_description != after.location_description {
        diffs.push(create_diff_opt(
            event_id,
            &after.id,
            "location_description",
            "string",
            before.location_description.as_deref(),
            after.location_description.as_deref(),
            observed_at,
        ));
        categories.insert(RevisionCategory::Geographic);
    }
    if !approx_eq_opt(before.latitude, after.latitude)
        || !approx_eq_opt(before.longitude, after.longitude)
    {
        diffs.push(create_diff_opt(
            event_id,
            &after.id,
            "latitude",
            "float",
            before.latitude.map(|v| format!("{:.6}", v)).as_deref(),
            after.latitude.map(|v| format!("{:.6}", v)).as_deref(),
            observed_at,
        ));
        diffs.push(create_diff_opt(
            event_id,
            &after.id,
            "longitude",
            "float",
            before.longitude.map(|v| format!("{:.6}", v)).as_deref(),
            after.longitude.map(|v| format!("{:.6}", v)).as_deref(),
            observed_at,
        ));
        categories.insert(RevisionCategory::Geographic);
    }

    // 3. Status fields
    if before.arrest != after.arrest {
        diffs.push(create_diff(
            event_id,
            &after.id,
            "arrest",
            "boolean",
            Some(&before.arrest.to_string()),
            Some(&after.arrest.to_string()),
            ChangeType::Modified,
            observed_at,
        ));
        categories.insert(RevisionCategory::Status);
    }
    if before.domestic != after.domestic {
        diffs.push(create_diff(
            event_id,
            &after.id,
            "domestic",
            "boolean",
            Some(&before.domestic.to_string()),
            Some(&after.domestic.to_string()),
            ChangeType::Modified,
            observed_at,
        ));
        categories.insert(RevisionCategory::Status);
    }

    // 4. Temporal fields
    if before.incident_date != after.incident_date {
        diffs.push(create_diff(
            event_id,
            &after.id,
            "incident_date",
            "timestamp",
            Some(&before.incident_date.to_rfc3339()),
            Some(&after.incident_date.to_rfc3339()),
            ChangeType::Modified,
            observed_at,
        ));
        categories.insert(RevisionCategory::Temporal);
    }
    if before.incident_year != after.incident_year {
        diffs.push(create_diff(
            event_id,
            &after.id,
            "incident_year",
            "integer",
            Some(&before.incident_year.to_string()),
            Some(&after.incident_year.to_string()),
            ChangeType::Modified,
            observed_at,
        ));
        categories.insert(RevisionCategory::Temporal);
    }

    // 5. Metadata field
    if before.source_updated_at != after.source_updated_at {
        diffs.push(create_diff(
            event_id,
            &after.id,
            "updated_on",
            "timestamp",
            Some(&before.source_updated_at.to_rfc3339()),
            Some(&after.source_updated_at.to_rfc3339()),
            ChangeType::Modified,
            observed_at,
        ));
        categories.insert(RevisionCategory::Metadata);
    }

    // Case number
    if before.case_number != after.case_number {
        diffs.push(create_diff_opt(
            event_id,
            &after.id,
            "case_number",
            "string",
            before.case_number.as_deref(),
            after.case_number.as_deref(),
            observed_at,
        ));
    }

    let mut cat_vec: Vec<RevisionCategory> = categories.into_iter().collect();
    cat_vec.sort_by_key(|c| c.as_str());

    (diffs, cat_vec)
}

fn create_diff(
    event_id: Uuid,
    record_id: &str,
    field_name: &str,
    field_type: &str,
    old_value: Option<&str>,
    new_value: Option<&str>,
    change_type: ChangeType,
    observed_at: DateTime<Utc>,
) -> FieldDifference {
    FieldDifference {
        event_id,
        record_id: record_id.to_string(),
        field_name: field_name.to_string(),
        field_type: field_type.to_string(),
        old_value: old_value.map(|s| s.to_string()),
        new_value: new_value.map(|s| s.to_string()),
        change_type,
        observed_at,
    }
}

fn create_diff_opt(
    event_id: Uuid,
    record_id: &str,
    field_name: &str,
    field_type: &str,
    old_val: Option<&str>,
    new_val: Option<&str>,
    observed_at: DateTime<Utc>,
) -> FieldDifference {
    let change_type = match (old_val, new_val) {
        (None, Some(_)) => ChangeType::Added,
        (Some(_), None) => ChangeType::Removed,
        _ => ChangeType::Modified,
    };

    FieldDifference {
        event_id,
        record_id: record_id.to_string(),
        field_name: field_name.to_string(),
        field_type: field_type.to_string(),
        old_value: old_val.map(|s| s.to_string()),
        new_value: new_val.map(|s| s.to_string()),
        change_type,
        observed_at,
    }
}

fn approx_eq_opt(a: Option<f64>, b: Option<f64>) -> bool {
    match (a, b) {
        (Some(x), Some(y)) => (x - y).abs() < 1e-6,
        (None, None) => true,
        _ => false,
    }
}
