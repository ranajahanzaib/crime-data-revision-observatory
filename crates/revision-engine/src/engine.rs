//! Core Revision Engine: pure domain logic for revision detection,
//! event classification, and ledger versioning.

use chrono::{DateTime, Utc};
use domain::{
    ChangeType, ConfidenceStatus, FieldDifference, NormalizedCrimeRecord, ObservedRecordVersion,
    RecordPresenceStatus, RevisionCategory, RevisionEvent, RevisionEventType,
};
use normalization::{
    compute_field_differences, compute_full_hash, compute_payload_hash, NORMALIZATION_VERSION,
};
use uuid::Uuid;

/// Outcome of processing an incoming record against its previous observed state.
#[derive(Debug, Clone)]
pub struct RevisionEvaluation {
    pub new_version: ObservedRecordVersion,
    pub event: RevisionEvent,
    pub field_differences: Vec<FieldDifference>,
}

/// The pure, side-effect-free Revision Engine.
#[derive(Debug, Clone, Default)]
pub struct RevisionEngine {
    pub dataset_id: String,
    pub missing_confirmation_threshold: u32,
}

impl RevisionEngine {
    pub fn new(dataset_id: impl Into<String>) -> Self {
        Self {
            dataset_id: dataset_id.into(),
            missing_confirmation_threshold: 2, // Conservative: 2 consecutive complete scans required for confirmation
        }
    }

    /// Evaluates an ingested normalized record against its previous observed version.
    ///
    /// Returns `None` if the incoming record is identical to the previous observed state
    /// (idempotent; prevents duplicate event generation).
    pub fn evaluate_record(
        &self,
        incoming: &NormalizedCrimeRecord,
        previous_version: Option<&ObservedRecordVersion>,
        sync_run_id: Uuid,
        observed_at: DateTime<Utc>,
        is_bootstrap: bool,
    ) -> Option<RevisionEvaluation> {
        let current_payload_hash = compute_payload_hash(incoming);
        let current_full_hash = compute_full_hash(incoming);

        match previous_version {
            None => {
                // First time this record is observed by the observatory.
                let event_type = if is_bootstrap {
                    RevisionEventType::BaselineObserved
                } else {
                    RevisionEventType::RecordAdded
                };

                let version_id = Uuid::new_v4();
                let event_id = Uuid::new_v4();

                let new_version = ObservedRecordVersion {
                    record_id: incoming.id.clone(),
                    version_id,
                    version_sequence: 1,
                    payload_hash: current_payload_hash.clone(),
                    full_hash: current_full_hash,
                    first_observed_at: observed_at,
                    last_observed_at: observed_at,
                    observed_valid_from: observed_at,
                    observed_valid_to: None,
                    source_updated_at: incoming.source_updated_at,
                    presence_status: RecordPresenceStatus::Present,
                    sync_run_id,
                    schema_version: NORMALIZATION_VERSION.to_string(),
                    normalized_payload: incoming.clone(),
                };

                let event = RevisionEvent {
                    event_id,
                    dataset_id: self.dataset_id.clone(),
                    record_id: incoming.id.clone(),
                    event_type,
                    event_sequence: 1,
                    sync_run_id,
                    previous_version_id: None,
                    current_version_id: version_id,
                    previous_payload_hash: None,
                    current_payload_hash,
                    source_updated_at_before: None,
                    source_updated_at_after: incoming.source_updated_at,
                    detected_at: observed_at,
                    observed_at,
                    incident_date: Some(incoming.incident_date),
                    changed_field_count: 0,
                    revision_categories: if is_bootstrap {
                        vec![]
                    } else {
                        vec![RevisionCategory::Structural]
                    },
                    schema_version: NORMALIZATION_VERSION.to_string(),
                    confidence_status: ConfidenceStatus::High,
                };

                Some(RevisionEvaluation {
                    new_version,
                    event,
                    field_differences: vec![],
                })
            }
            Some(prev) => {
                // Record was previously observed. Check for reappearance from missing state first.
                let is_reappearance = prev.presence_status
                    == RecordPresenceStatus::MissingCandidate
                    || prev.presence_status == RecordPresenceStatus::MissingConfirmed;

                if is_reappearance {
                    let version_id = Uuid::new_v4();
                    let event_id = Uuid::new_v4();
                    let next_seq = prev.version_sequence + 1;

                    let (diffs, mut categories) = compute_field_differences(
                        event_id,
                        observed_at,
                        &prev.normalized_payload,
                        incoming,
                    );

                    categories.push(RevisionCategory::Structural);
                    categories.sort_by_key(|c| c.as_str());
                    categories.dedup();

                    let new_version = ObservedRecordVersion {
                        record_id: incoming.id.clone(),
                        version_id,
                        version_sequence: next_seq,
                        payload_hash: current_payload_hash.clone(),
                        full_hash: current_full_hash,
                        first_observed_at: prev.first_observed_at,
                        last_observed_at: observed_at,
                        observed_valid_from: observed_at,
                        observed_valid_to: None,
                        source_updated_at: incoming.source_updated_at,
                        presence_status: RecordPresenceStatus::Present,
                        sync_run_id,
                        schema_version: NORMALIZATION_VERSION.to_string(),
                        normalized_payload: incoming.clone(),
                    };

                    let event = RevisionEvent {
                        event_id,
                        dataset_id: self.dataset_id.clone(),
                        record_id: incoming.id.clone(),
                        event_type: RevisionEventType::RecordReappeared,
                        event_sequence: next_seq,
                        sync_run_id,
                        previous_version_id: Some(prev.version_id),
                        current_version_id: version_id,
                        previous_payload_hash: Some(prev.payload_hash.clone()),
                        current_payload_hash,
                        source_updated_at_before: Some(prev.source_updated_at),
                        source_updated_at_after: incoming.source_updated_at,
                        detected_at: observed_at,
                        observed_at,
                        incident_date: Some(incoming.incident_date),
                        changed_field_count: diffs.len(),
                        revision_categories: categories,
                        schema_version: NORMALIZATION_VERSION.to_string(),
                        confidence_status: ConfidenceStatus::High,
                    };

                    return Some(RevisionEvaluation {
                        new_version,
                        event,
                        field_differences: diffs,
                    });
                }

                // Both states are present: compare substantive business payload hash.
                if current_payload_hash == prev.payload_hash {
                    // Substantive content is identical!
                    // Check if only source metadata timestamp updated
                    if incoming.source_updated_at > prev.source_updated_at {
                        let version_id = Uuid::new_v4();
                        let event_id = Uuid::new_v4();
                        let next_seq = prev.version_sequence + 1;

                        let diff = FieldDifference {
                            event_id,
                            record_id: incoming.id.clone(),
                            field_name: "updated_on".to_string(),
                            field_type: "timestamp".to_string(),
                            old_value: Some(prev.source_updated_at.to_rfc3339()),
                            new_value: Some(incoming.source_updated_at.to_rfc3339()),
                            change_type: ChangeType::Modified,
                            observed_at,
                        };

                        let new_version = ObservedRecordVersion {
                            record_id: incoming.id.clone(),
                            version_id,
                            version_sequence: next_seq,
                            payload_hash: current_payload_hash.clone(),
                            full_hash: current_full_hash,
                            first_observed_at: prev.first_observed_at,
                            last_observed_at: observed_at,
                            observed_valid_from: observed_at,
                            observed_valid_to: None,
                            source_updated_at: incoming.source_updated_at,
                            presence_status: RecordPresenceStatus::Present,
                            sync_run_id,
                            schema_version: NORMALIZATION_VERSION.to_string(),
                            normalized_payload: incoming.clone(),
                        };

                        let event = RevisionEvent {
                            event_id,
                            dataset_id: self.dataset_id.clone(),
                            record_id: incoming.id.clone(),
                            event_type: RevisionEventType::MetadataUpdated,
                            event_sequence: next_seq,
                            sync_run_id,
                            previous_version_id: Some(prev.version_id),
                            current_version_id: version_id,
                            previous_payload_hash: Some(prev.payload_hash.clone()),
                            current_payload_hash,
                            source_updated_at_before: Some(prev.source_updated_at),
                            source_updated_at_after: incoming.source_updated_at,
                            detected_at: observed_at,
                            observed_at,
                            incident_date: Some(incoming.incident_date),
                            changed_field_count: 1,
                            revision_categories: vec![RevisionCategory::Metadata],
                            schema_version: NORMALIZATION_VERSION.to_string(),
                            confidence_status: ConfidenceStatus::High,
                        };

                        Some(RevisionEvaluation {
                            new_version,
                            event,
                            field_differences: vec![diff],
                        })
                    } else {
                        // Completely identical record state (idempotent synchronization)
                        None
                    }
                } else {
                    // Substantive business modification!
                    let version_id = Uuid::new_v4();
                    let event_id = Uuid::new_v4();
                    let next_seq = prev.version_sequence + 1;

                    let (diffs, categories) = compute_field_differences(
                        event_id,
                        observed_at,
                        &prev.normalized_payload,
                        incoming,
                    );

                    let new_version = ObservedRecordVersion {
                        record_id: incoming.id.clone(),
                        version_id,
                        version_sequence: next_seq,
                        payload_hash: current_payload_hash.clone(),
                        full_hash: current_full_hash,
                        first_observed_at: prev.first_observed_at,
                        last_observed_at: observed_at,
                        observed_valid_from: observed_at,
                        observed_valid_to: None,
                        source_updated_at: incoming.source_updated_at,
                        presence_status: RecordPresenceStatus::Present,
                        sync_run_id,
                        schema_version: NORMALIZATION_VERSION.to_string(),
                        normalized_payload: incoming.clone(),
                    };

                    let event = RevisionEvent {
                        event_id,
                        dataset_id: self.dataset_id.clone(),
                        record_id: incoming.id.clone(),
                        event_type: RevisionEventType::RecordModified,
                        event_sequence: next_seq,
                        sync_run_id,
                        previous_version_id: Some(prev.version_id),
                        current_version_id: version_id,
                        previous_payload_hash: Some(prev.payload_hash.clone()),
                        current_payload_hash,
                        source_updated_at_before: Some(prev.source_updated_at),
                        source_updated_at_after: incoming.source_updated_at,
                        detected_at: observed_at,
                        observed_at,
                        incident_date: Some(incoming.incident_date),
                        changed_field_count: diffs.len(),
                        revision_categories: categories,
                        schema_version: NORMALIZATION_VERSION.to_string(),
                        confidence_status: ConfidenceStatus::High,
                    };

                    Some(RevisionEvaluation {
                        new_version,
                        event,
                        field_differences: diffs,
                    })
                }
            }
        }
    }

    /// Evaluates the absence of a record during a verified qualifying reconciliation scan.
    pub fn evaluate_absence(
        &self,
        prev: &ObservedRecordVersion,
        consecutive_absent_scans: u32,
        reconciliation_run_id: Uuid,
        observed_at: DateTime<Utc>,
    ) -> RevisionEvaluation {
        let is_confirmed = consecutive_absent_scans >= self.missing_confirmation_threshold;
        let event_type = if is_confirmed {
            RevisionEventType::MissingConfirmed
        } else {
            RevisionEventType::MissingCandidate
        };

        let presence_status = if is_confirmed {
            RecordPresenceStatus::MissingConfirmed
        } else {
            RecordPresenceStatus::MissingCandidate
        };

        let version_id = Uuid::new_v4();
        let event_id = Uuid::new_v4();
        let next_seq = prev.version_sequence + 1;

        let new_version = ObservedRecordVersion {
            record_id: prev.record_id.clone(),
            version_id,
            version_sequence: next_seq,
            payload_hash: prev.payload_hash.clone(),
            full_hash: prev.full_hash.clone(),
            first_observed_at: prev.first_observed_at,
            last_observed_at: observed_at,
            observed_valid_from: observed_at,
            observed_valid_to: None,
            source_updated_at: prev.source_updated_at,
            presence_status,
            sync_run_id: reconciliation_run_id,
            schema_version: NORMALIZATION_VERSION.to_string(),
            normalized_payload: prev.normalized_payload.clone(),
        };

        let event = RevisionEvent {
            event_id,
            dataset_id: self.dataset_id.clone(),
            record_id: prev.record_id.clone(),
            event_type,
            event_sequence: next_seq,
            sync_run_id: reconciliation_run_id,
            previous_version_id: Some(prev.version_id),
            current_version_id: version_id,
            previous_payload_hash: Some(prev.payload_hash.clone()),
            current_payload_hash: prev.payload_hash.clone(),
            source_updated_at_before: Some(prev.source_updated_at),
            source_updated_at_after: prev.source_updated_at,
            detected_at: observed_at,
            observed_at,
            incident_date: Some(prev.normalized_payload.incident_date),
            changed_field_count: 0,
            revision_categories: vec![RevisionCategory::Structural],
            schema_version: NORMALIZATION_VERSION.to_string(),
            confidence_status: if is_confirmed {
                ConfidenceStatus::High
            } else {
                ConfidenceStatus::Provisional
            },
        };

        RevisionEvaluation {
            new_version,
            event,
            field_differences: vec![],
        }
    }
}
