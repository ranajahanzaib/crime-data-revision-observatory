//! Cryptographic deterministic fingerprinting using BLAKE3.

use domain::NormalizedCrimeRecord;

/// Computes a deterministic BLAKE3 payload hash for substantive business fields.
///
/// NOTE: Excludes `source_updated_at` and all observatory observation metadata so that
/// timestamp-only touches do not alter the substantive business payload fingerprint.
pub fn compute_payload_hash(record: &NormalizedCrimeRecord) -> String {
    let mut hasher = blake3::Hasher::new();

    hasher.update(b"v1:");
    hasher.update(record.id.as_bytes());
    hasher.update(b"|");
    hasher.update(record.case_number.as_deref().unwrap_or("").as_bytes());
    hasher.update(b"|");
    hasher.update(record.incident_date.to_rfc3339().as_bytes());
    hasher.update(b"|");
    hasher.update(record.block.as_bytes());
    hasher.update(b"|");
    hasher.update(record.iucr.as_bytes());
    hasher.update(b"|");
    hasher.update(record.primary_type.as_bytes());
    hasher.update(b"|");
    hasher.update(record.description.as_bytes());
    hasher.update(b"|");
    hasher.update(
        record
            .location_description
            .as_deref()
            .unwrap_or("")
            .as_bytes(),
    );
    hasher.update(b"|");
    hasher.update(if record.arrest { b"1" } else { b"0" });
    hasher.update(b"|");
    hasher.update(if record.domestic { b"1" } else { b"0" });
    hasher.update(b"|");
    hasher.update(record.beat.as_deref().unwrap_or("").as_bytes());
    hasher.update(b"|");
    hasher.update(record.district.as_deref().unwrap_or("").as_bytes());
    hasher.update(b"|");
    hasher.update(
        record
            .ward
            .map(|w| w.to_string())
            .unwrap_or_default()
            .as_bytes(),
    );
    hasher.update(b"|");
    hasher.update(
        record
            .community_area
            .map(|c| c.to_string())
            .unwrap_or_default()
            .as_bytes(),
    );
    hasher.update(b"|");
    hasher.update(record.fbi_code.as_deref().unwrap_or("").as_bytes());
    hasher.update(b"|");
    hasher.update(
        record
            .x_coordinate
            .map(|x| format!("{:.2}", x))
            .unwrap_or_default()
            .as_bytes(),
    );
    hasher.update(b"|");
    hasher.update(
        record
            .y_coordinate
            .map(|y| format!("{:.2}", y))
            .unwrap_or_default()
            .as_bytes(),
    );
    hasher.update(b"|");
    hasher.update(record.incident_year.to_string().as_bytes());
    hasher.update(b"|");
    hasher.update(
        record
            .latitude
            .map(|lat| format!("{:.6}", lat))
            .unwrap_or_default()
            .as_bytes(),
    );
    hasher.update(b"|");
    hasher.update(
        record
            .longitude
            .map(|lon| format!("{:.6}", lon))
            .unwrap_or_default()
            .as_bytes(),
    );

    hasher.finalize().to_hex().to_string()
}

/// Computes a full BLAKE3 fingerprint including `source_updated_at`.
pub fn compute_full_hash(record: &NormalizedCrimeRecord) -> String {
    let payload_hash = compute_payload_hash(record);
    let mut hasher = blake3::Hasher::new();
    hasher.update(payload_hash.as_bytes());
    hasher.update(b"|");
    hasher.update(record.source_updated_at.to_rfc3339().as_bytes());
    hasher.finalize().to_hex().to_string()
}
