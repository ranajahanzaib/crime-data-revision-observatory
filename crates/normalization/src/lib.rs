//! Normalization and fingerprinting exports and tests.

pub mod diff;
pub mod fingerprint;
pub mod normalizer;

pub use diff::*;
pub use fingerprint::*;
pub use normalizer::*;

#[cfg(test)]
mod tests {
    use super::*;
    use domain::SourceCrimeRecord;

    #[test]
    fn test_normalization_and_fingerprint_deterministic() {
        let raw = SourceCrimeRecord {
            id: "13500123".to_string(),
            case_number: Some(" JH500123 ".to_string()),
            date: Some("05/15/2024 10:30:00 PM".to_string()),
            block: Some("043XX S COTTAGE GROVE AVE".to_string()),
            iucr: Some("460".to_string()), // 3 digits -> should pad to 0460
            primary_type: Some("BATTERY".to_string()),
            description: Some("SIMPLE".to_string()),
            location_description: Some("SIDEWALK".to_string()),
            arrest: Some(serde_json::json!("true")),
            domestic: Some(serde_json::json!(0)),
            beat: Some("0222".to_string()),
            district: Some("002".to_string()),
            ward: Some(serde_json::json!("4")),
            community_area: Some(serde_json::json!(39)),
            fbi_code: Some("08B".to_string()),
            x_coordinate: Some(serde_json::json!(1182000.5)),
            y_coordinate: Some(serde_json::json!(1875000.2)),
            year: Some(serde_json::json!("2024")),
            updated_on: Some("2024-05-20T12:00:00".to_string()),
            latitude: Some(serde_json::json!("41.815234")),
            longitude: Some(serde_json::json!("-87.606789")),
            location: None,
        };

        let norm = normalize_record(&raw).expect("normalize should succeed");
        assert_eq!(norm.id, "13500123");
        assert_eq!(norm.iucr, "0460");
        assert_eq!(norm.arrest, true);
        assert_eq!(norm.domestic, false);
        assert_eq!(norm.ward, Some(4));
        assert_eq!(norm.community_area, Some(39));

        let hash1 = compute_payload_hash(&norm);
        let hash2 = compute_payload_hash(&norm);
        assert_eq!(hash1, hash2, "Payload hash must be deterministic");

        // Now test that updating only updated_on changes full_hash but NOT payload_hash
        let mut modified_time_only = norm.clone();
        modified_time_only.source_updated_at = chrono::Utc::now();
        assert_eq!(
            compute_payload_hash(&norm),
            compute_payload_hash(&modified_time_only),
            "Payload hash must not change for timestamp-only updates"
        );
        assert_ne!(
            compute_full_hash(&norm),
            compute_full_hash(&modified_time_only),
            "Full hash must change for timestamp-only updates"
        );
    }
}
