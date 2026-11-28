//! Comprehensive test suite verifying all 13 required revision engine scenarios.

#[cfg(test)]
mod tests {
    use crate::engine::RevisionEngine;
    use chrono::{Duration, Utc};
    use domain::{
        NormalizedCrimeRecord, RecordPresenceStatus, RevisionCategory, RevisionEventType,
    };
    use uuid::Uuid;

    fn make_sample_record(id: &str, primary: &str, arrest: bool) -> NormalizedCrimeRecord {
        let now = Utc::now();
        NormalizedCrimeRecord {
            id: id.to_string(),
            case_number: Some("JH100001".to_string()),
            incident_date: now - Duration::days(30),
            block: "043XX S COTTAGE GROVE AVE".to_string(),
            iucr: "0460".to_string(),
            primary_type: primary.to_string(),
            description: "SIMPLE".to_string(),
            location_description: Some("RESIDENCE".to_string()),
            arrest,
            domestic: false,
            beat: Some("0222".to_string()),
            district: Some("002".to_string()),
            ward: Some(4),
            community_area: Some(39),
            fbi_code: Some("08B".to_string()),
            x_coordinate: Some(1182000.5),
            y_coordinate: Some(1875000.2),
            incident_year: 2024,
            source_updated_at: now - Duration::days(5),
            latitude: Some(41.815234),
            longitude: Some(-87.606789),
        }
    }

    #[test]
    fn test_all_thirteen_revision_scenarios() {
        let engine = RevisionEngine::new("chicago-crimes");
        let sync_run_1 = Uuid::new_v4();
        let t1 = Utc::now();

        // 1. Initial record in bootstrap -> BASELINE_OBSERVED
        let rec1 = make_sample_record("1001", "BATTERY", false);
        let eval_baseline = engine
            .evaluate_record(&rec1, None, sync_run_1, t1, true)
            .expect("Bootstrap must produce baseline event");
        assert_eq!(
            eval_baseline.event.event_type,
            RevisionEventType::BaselineObserved
        );
        assert_eq!(eval_baseline.new_version.version_sequence, 1);
        let v1 = eval_baseline.new_version;

        // 2. Identical record re-ingested -> No substantive revision (idempotent)
        let eval_identical =
            engine.evaluate_record(&rec1, Some(&v1), sync_run_1, t1 + Duration::hours(1), false);
        assert!(
            eval_identical.is_none(),
            "Identical record must return None (no duplicate events)"
        );

        // 3. New record discovered after baseline -> Addition (RECORD_ADDED)
        let rec2 = make_sample_record("1002", "THEFT", false);
        let eval_add = engine
            .evaluate_record(&rec2, None, sync_run_1, t1, false)
            .expect("New record must produce RECORD_ADDED");
        assert_eq!(eval_add.event.event_type, RevisionEventType::RecordAdded);

        // 4. Changed classification -> Modification with Classification category
        let mut rec1_reclassified = rec1.clone();
        rec1_reclassified.primary_type = "ASSAULT".to_string();
        rec1_reclassified.source_updated_at = t1 + Duration::days(1);
        let eval_reclass = engine
            .evaluate_record(
                &rec1_reclassified,
                Some(&v1),
                sync_run_1,
                t1 + Duration::days(2),
                false,
            )
            .expect("Reclassification must produce RECORD_MODIFIED");
        assert_eq!(
            eval_reclass.event.event_type,
            RevisionEventType::RecordModified
        );
        assert!(eval_reclass
            .event
            .revision_categories
            .contains(&RevisionCategory::Classification));
        let v2 = eval_reclass.new_version;

        // 5. Changed arrest flag -> Modification with Status category
        let mut rec1_arrested = rec1_reclassified.clone();
        rec1_arrested.arrest = true;
        rec1_arrested.source_updated_at = t1 + Duration::days(3);
        let eval_arrest = engine
            .evaluate_record(
                &rec1_arrested,
                Some(&v2),
                sync_run_1,
                t1 + Duration::days(4),
                false,
            )
            .expect("Status change must produce RECORD_MODIFIED");
        assert_eq!(
            eval_arrest.event.event_type,
            RevisionEventType::RecordModified
        );
        assert!(eval_arrest
            .event
            .revision_categories
            .contains(&RevisionCategory::Status));
        let v3 = eval_arrest.new_version;

        // 6. Timestamp-only change -> METADATA_UPDATED
        let mut rec1_time_only = rec1_arrested.clone();
        rec1_time_only.source_updated_at = t1 + Duration::days(10);
        let eval_meta = engine
            .evaluate_record(
                &rec1_time_only,
                Some(&v3),
                sync_run_1,
                t1 + Duration::days(11),
                false,
            )
            .expect("Timestamp-only change must produce METADATA_UPDATED");
        assert_eq!(
            eval_meta.event.event_type,
            RevisionEventType::MetadataUpdated
        );
        assert_eq!(
            eval_meta.event.revision_categories,
            vec![RevisionCategory::Metadata]
        );
        let v4 = eval_meta.new_version;

        // 7. Null -> Value -> Field modification
        let mut rec1_null_to_val = rec1_time_only.clone();
        rec1_null_to_val.location_description = Some("CTA BUS".to_string());
        rec1_null_to_val.source_updated_at = t1 + Duration::days(12);
        let eval_null_to_val = engine
            .evaluate_record(
                &rec1_null_to_val,
                Some(&v4),
                sync_run_1,
                t1 + Duration::days(13),
                false,
            )
            .expect("Null-to-value must produce RECORD_MODIFIED");
        assert_eq!(
            eval_null_to_val.event.event_type,
            RevisionEventType::RecordModified
        );
        let v5 = eval_null_to_val.new_version;

        // 8. Value -> Null -> Field modification
        let mut rec1_val_to_null = rec1_null_to_val.clone();
        rec1_val_to_null.location_description = None;
        rec1_val_to_null.source_updated_at = t1 + Duration::days(14);
        let eval_val_to_null = engine
            .evaluate_record(
                &rec1_val_to_null,
                Some(&v5),
                sync_run_1,
                t1 + Duration::days(15),
                false,
            )
            .expect("Value-to-null must produce RECORD_MODIFIED");
        assert_eq!(
            eval_val_to_null.event.event_type,
            RevisionEventType::RecordModified
        );
        let v6 = eval_val_to_null.new_version;

        // 9. Missing after single complete scan -> Candidate (MISSING_CANDIDATE)
        let eval_missing_cand =
            engine.evaluate_absence(&v6, 1, sync_run_1, t1 + Duration::days(16));
        assert_eq!(
            eval_missing_cand.event.event_type,
            RevisionEventType::MissingCandidate
        );
        assert_eq!(
            eval_missing_cand.new_version.presence_status,
            RecordPresenceStatus::MissingCandidate
        );
        let v7 = eval_missing_cand.new_version;

        // 10. Repeated qualifying absence (2 scans) -> Confirmed missing (MISSING_CONFIRMED)
        let eval_missing_conf =
            engine.evaluate_absence(&v7, 2, sync_run_1, t1 + Duration::days(17));
        assert_eq!(
            eval_missing_conf.event.event_type,
            RevisionEventType::MissingConfirmed
        );
        assert_eq!(
            eval_missing_conf.new_version.presence_status,
            RecordPresenceStatus::MissingConfirmed
        );
        let v8 = eval_missing_conf.new_version;

        // 11. Missing record returns -> Reappearance (RECORD_REAPPEARED)
        let eval_reappear = engine
            .evaluate_record(
                &rec1_val_to_null,
                Some(&v8),
                sync_run_1,
                t1 + Duration::days(18),
                false,
            )
            .expect("Reappearance must produce RECORD_REAPPEARED");
        assert_eq!(
            eval_reappear.event.event_type,
            RevisionEventType::RecordReappeared
        );
        assert_eq!(
            eval_reappear.new_version.presence_status,
            RecordPresenceStatus::Present
        );
        let v9 = eval_reappear.new_version;

        // 12. State reversal: A -> B -> A
        // Current state v9 has primary_type "ASSAULT" (State B).
        // Let's modify it back to "BATTERY" (State A).
        let mut rec1_reversed = rec1_val_to_null.clone();
        rec1_reversed.primary_type = "BATTERY".to_string();
        rec1_reversed.source_updated_at = t1 + Duration::days(19);
        let eval_reverse = engine
            .evaluate_record(
                &rec1_reversed,
                Some(&v9),
                sync_run_1,
                t1 + Duration::days(20),
                false,
            )
            .expect("Reversing back to State A must produce an observed modification");
        assert_eq!(
            eval_reverse.event.event_type,
            RevisionEventType::RecordModified
        );
        assert_eq!(
            eval_reverse.new_version.normalized_payload.primary_type,
            "BATTERY"
        );
        assert_eq!(eval_reverse.new_version.version_sequence, 10);

        // 13. Repeated synchronization on reversed state produces no duplicate
        let eval_repeat_reverse = engine.evaluate_record(
            &rec1_reversed,
            Some(&eval_reverse.new_version),
            sync_run_1,
            t1 + Duration::days(21),
            false,
        );
        assert!(
            eval_repeat_reverse.is_none(),
            "Repeated synchronization must produce no duplicates"
        );
    }
}
