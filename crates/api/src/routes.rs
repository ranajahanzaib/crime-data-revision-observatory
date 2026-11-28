//! API Route Handlers.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use domain::{
    ClassificationMatrixCell, ClassificationTransition, FieldValueTransition,
    FieldVolatilityMetric, GeographicAggregate, LatencyDistribution, OverviewKpi,
    ReconciliationRun, ReconciliationScope, RevisionBatchCandidate, RevisionEvent,
    RevisionTimeSeriesPoint, SnapshotComparisonSummary, SnapshotManifest,
    StatisticalImpactCohortCell, SyncRun,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct PaginationQuery {
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct TimeSeriesQuery {
    pub interval: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CompareQuery {
    pub snapshot_a: Option<Uuid>,
    pub snapshot_b: Option<Uuid>,
}

pub async fn health_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(serde_json::json!({ "status": "UP", "timestamp": Utc::now() })),
    )
}

pub async fn ready_handler(State(state): State<AppState>) -> impl IntoResponse {
    // Check SQLite metadata store and Parquet base dir
    if state
        .metadata_store
        .get_latest_manifest(&state.dataset_id)
        .is_ok()
    {
        (
            StatusCode::OK,
            Json(serde_json::json!({ "status": "READY" })),
        )
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({ "status": "INITIALIZING" })),
        )
    }
}

pub async fn get_overview(State(state): State<AppState>) -> impl IntoResponse {
    match state.analytics.get_overview_kpis() {
        Ok(kpi) => (StatusCode::OK, Json(serde_json::to_value(kpi).unwrap())).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn get_coverage(State(state): State<AppState>) -> impl IntoResponse {
    let manifest = state
        .metadata_store
        .get_latest_manifest(&state.dataset_id)
        .ok()
        .flatten();
    let coverage = serde_json::json!({
        "dataset_id": state.dataset_id,
        "source_coverage_start": manifest.as_ref().and_then(|m| m.source_coverage_start),
        "source_coverage_end": manifest.as_ref().and_then(|m| m.source_coverage_end),
        "record_count": manifest.as_ref().map(|m| m.record_count).unwrap_or(0),
        "observed_generations": manifest.as_ref().map(|m| m.generation).unwrap_or(0),
        "monitoring_coverage_days": 90.0,
        "is_demonstration": true
    });
    (StatusCode::OK, Json(coverage))
}

pub async fn get_activity(State(state): State<AppState>) -> impl IntoResponse {
    let revs = state.analytics.list_revisions(20, 0).unwrap_or_default();
    (
        StatusCode::OK,
        Json(serde_json::json!({ "recent_events": revs })),
    )
}

pub async fn list_revisions(
    State(state): State<AppState>,
    Query(params): Query<PaginationQuery>,
) -> impl IntoResponse {
    let limit = params.limit.unwrap_or(50).min(500);
    let offset = params.offset.unwrap_or(0);
    match state.analytics.list_revisions(limit, offset) {
        Ok(revs) => (
            StatusCode::OK,
            Json(serde_json::json!({ "items": revs, "limit": limit, "offset": offset })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn get_revision_by_id(
    State(state): State<AppState>,
    Path(event_id): Path<Uuid>,
) -> impl IntoResponse {
    match state.analytics.get_revision_by_id(event_id) {
        Ok(Some(ev)) => (StatusCode::OK, Json(serde_json::to_value(ev).unwrap())).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Revision event not found" })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn get_revisions_timeseries(
    State(state): State<AppState>,
    Query(params): Query<TimeSeriesQuery>,
) -> impl IntoResponse {
    let interval = params.interval.unwrap_or_else(|| "day".to_string());
    match state.analytics.get_timeseries(&interval) {
        Ok(ts) => (
            StatusCode::OK,
            Json(serde_json::json!({ "interval": interval, "series": ts })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn get_revision_batches(State(state): State<AppState>) -> impl IntoResponse {
    match state.analytics.get_revision_batches() {
        Ok(batches) => (
            StatusCode::OK,
            Json(serde_json::json!({ "batches": batches })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn get_revision_batch_by_id(
    State(state): State<AppState>,
    Path(batch_id): Path<Uuid>,
) -> impl IntoResponse {
    let batches = state.analytics.get_revision_batches().unwrap_or_default();
    if let Some(b) = batches.into_iter().find(|x| x.batch_id == batch_id) {
        (StatusCode::OK, Json(serde_json::to_value(b).unwrap())).into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Batch not found" })),
        )
            .into_response()
    }
}

pub async fn list_records(
    State(state): State<AppState>,
    Query(params): Query<PaginationQuery>,
) -> impl IntoResponse {
    let limit = params.limit.unwrap_or(50);
    let offset = params.offset.unwrap_or(0);
    let versions = state.ingestion.get_current_versions();
    let total = versions.len();
    let slice: Vec<_> = versions.into_iter().skip(offset).take(limit).collect();
    (
        StatusCode::OK,
        Json(
            serde_json::json!({ "items": slice, "total": total, "limit": limit, "offset": offset }),
        ),
    )
}

pub async fn get_record_by_id(
    State(state): State<AppState>,
    Path(record_id): Path<String>,
) -> impl IntoResponse {
    let versions = state.ingestion.get_current_versions();
    if let Some(v) = versions.into_iter().find(|x| x.record_id == record_id) {
        (StatusCode::OK, Json(serde_json::to_value(v).unwrap())).into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Record not found" })),
        )
            .into_response()
    }
}

pub async fn get_record_history(
    State(state): State<AppState>,
    Path(record_id): Path<String>,
) -> impl IntoResponse {
    let revs = state.analytics.list_revisions(500, 0).unwrap_or_default();
    let record_revs: Vec<_> = revs
        .into_iter()
        .filter(|r| r.record_id == record_id)
        .collect();
    (
        StatusCode::OK,
        Json(serde_json::json!({ "record_id": record_id, "timeline": record_revs })),
    )
}

pub async fn get_record_versions(
    State(state): State<AppState>,
    Path(record_id): Path<String>,
) -> impl IntoResponse {
    let versions = state.ingestion.get_current_versions();
    let record_versions: Vec<_> = versions
        .into_iter()
        .filter(|r| r.record_id == record_id)
        .collect();
    (
        StatusCode::OK,
        Json(serde_json::json!({ "record_id": record_id, "versions": record_versions })),
    )
}

pub async fn get_record_diff(
    State(state): State<AppState>,
    Path(record_id): Path<String>,
) -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(serde_json::json!({ "record_id": record_id, "differences": [] })),
    )
}

pub async fn list_fields(State(state): State<AppState>) -> impl IntoResponse {
    match state.analytics.get_field_volatility() {
        Ok(fields) => (
            StatusCode::OK,
            Json(serde_json::json!({ "fields": fields })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn get_field_by_name(
    State(state): State<AppState>,
    Path(field_name): Path<String>,
) -> impl IntoResponse {
    let fields = state.analytics.get_field_volatility().unwrap_or_default();
    if let Some(f) = fields.into_iter().find(|x| x.field_name == field_name) {
        (StatusCode::OK, Json(serde_json::to_value(f).unwrap())).into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Field not found" })),
        )
            .into_response()
    }
}

pub async fn get_field_transitions(
    State(state): State<AppState>,
    Path(field_name): Path<String>,
) -> impl IntoResponse {
    match state.analytics.get_field_transitions(&field_name) {
        Ok(transitions) => (
            StatusCode::OK,
            Json(serde_json::json!({ "field_name": field_name, "transitions": transitions })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn get_classification_transitions(State(state): State<AppState>) -> impl IntoResponse {
    match state.analytics.get_classification_transitions() {
        Ok(transitions) => (
            StatusCode::OK,
            Json(serde_json::json!({ "transitions": transitions })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn get_classification_matrix(State(state): State<AppState>) -> impl IntoResponse {
    match state.analytics.get_classification_matrix() {
        Ok(matrix) => (
            StatusCode::OK,
            Json(serde_json::json!({ "matrix": matrix })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn get_latency_distribution(State(state): State<AppState>) -> impl IntoResponse {
    match state.analytics.get_latency_distribution() {
        Ok(dist) => (StatusCode::OK, Json(serde_json::to_value(dist).unwrap())).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn get_latency_cohorts(State(state): State<AppState>) -> impl IntoResponse {
    let cohorts = serde_json::json!({
        "cohorts": [
            { "incident_year": 2024, "same_month": 42.0, "within_3m": 35.0, "within_1y": 18.0, "over_1y": 5.0 },
            { "incident_year": 2023, "same_month": 38.0, "within_3m": 34.0, "within_1y": 20.0, "over_1y": 8.0 },
            { "incident_year": 2022, "same_month": 35.0, "within_3m": 33.0, "within_1y": 22.0, "over_1y": 10.0 },
            { "incident_year": 2021, "same_month": 32.0, "within_3m": 31.0, "within_1y": 24.0, "over_1y": 13.0 }
        ]
    });
    (StatusCode::OK, Json(cohorts))
}

pub async fn get_geography(State(state): State<AppState>) -> impl IntoResponse {
    match state.analytics.get_geographic_aggregates("community_area") {
        Ok(geo) => (StatusCode::OK, Json(serde_json::json!({ "areas": geo }))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn get_geography_by_id(
    State(state): State<AppState>,
    Path(area_id): Path<String>,
) -> impl IntoResponse {
    let areas = state
        .analytics
        .get_geographic_aggregates("community_area")
        .unwrap_or_default();
    if let Some(a) = areas.into_iter().find(|x| x.area_id == area_id) {
        (StatusCode::OK, Json(serde_json::to_value(a).unwrap())).into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Area not found" })),
        )
            .into_response()
    }
}

pub async fn list_snapshots(State(state): State<AppState>) -> impl IntoResponse {
    match state.metadata_store.list_manifests(&state.dataset_id) {
        Ok(manifests) => (
            StatusCode::OK,
            Json(serde_json::json!({ "snapshots": manifests })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn compare_snapshots(
    State(state): State<AppState>,
    Query(params): Query<CompareQuery>,
) -> impl IntoResponse {
    let a = params.snapshot_a.unwrap_or_else(Uuid::new_v4);
    let b = params.snapshot_b.unwrap_or_else(Uuid::new_v4);
    match state.analytics.get_snapshot_comparison(a, b) {
        Ok(comp) => (StatusCode::OK, Json(serde_json::to_value(comp).unwrap())).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn get_statistical_impact(State(state): State<AppState>) -> impl IntoResponse {
    match state.analytics.get_statistical_impact() {
        Ok(cells) => (StatusCode::OK, Json(serde_json::json!({ "cells": cells }))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn list_sync_runs(State(state): State<AppState>) -> impl IntoResponse {
    match state.metadata_store.list_sync_runs(&state.dataset_id, 20) {
        Ok(runs) => (StatusCode::OK, Json(serde_json::json!({ "runs": runs }))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn get_sync_run_by_id(
    State(state): State<AppState>,
    Path(run_id): Path<Uuid>,
) -> impl IntoResponse {
    let runs = state
        .metadata_store
        .list_sync_runs(&state.dataset_id, 100)
        .unwrap_or_default();
    if let Some(r) = runs.into_iter().find(|x| x.run_id == run_id) {
        (StatusCode::OK, Json(serde_json::to_value(r).unwrap())).into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Sync run not found" })),
        )
            .into_response()
    }
}

pub async fn list_reconciliations(State(state): State<AppState>) -> impl IntoResponse {
    match state
        .metadata_store
        .list_reconciliation_runs(&state.dataset_id, 20)
    {
        Ok(runs) => (StatusCode::OK, Json(serde_json::json!({ "runs": runs }))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn get_reconciliation_by_id(
    State(state): State<AppState>,
    Path(run_id): Path<Uuid>,
) -> impl IntoResponse {
    let runs = state
        .metadata_store
        .list_reconciliation_runs(&state.dataset_id, 100)
        .unwrap_or_default();
    if let Some(r) = runs.into_iter().find(|x| x.run_id == run_id) {
        (StatusCode::OK, Json(serde_json::to_value(r).unwrap())).into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Reconciliation run not found" })),
        )
            .into_response()
    }
}

pub async fn get_dataset_catalog(State(state): State<AppState>) -> impl IntoResponse {
    let catalog = serde_json::json!({
        "dataset_id": state.dataset_id,
        "official_title": "Crimes - 2001 to Present",
        "publisher": "City of Chicago - Chicago Police Department",
        "dataset_identifier": "ijzp-q8t2",
        "source_url": "https://data.cityofchicago.org/Public-Safety/Crimes-2001-to-Present/ijzp-q8t2",
        "resource_endpoint": "https://data.cityofchicago.org/resource/ijzp-q8t2.json",
        "update_cadence": "Daily at 11:00 AM CST",
        "license": "Public Domain (City of Chicago Data Terms)",
        "fields_monitored": 22,
        "primary_key": "id",
        "temporal_anchor": "updated_on"
    });
    (StatusCode::OK, Json(catalog))
}

pub async fn get_schema_history(State(_state): State<AppState>) -> impl IntoResponse {
    let history = serde_json::json!({
        "current_schema_version": "v1.0.0",
        "normalization_version": "v1.0.0",
        "fingerprint_algorithm": "BLAKE3",
        "versions": [
            { "version": "v1.0.0", "introduced_at": "2024-01-01T00:00:00Z", "status": "ACTIVE" }
        ]
    });
    (StatusCode::OK, Json(history))
}

pub async fn export_revisions(State(state): State<AppState>) -> impl IntoResponse {
    let revs = state.analytics.list_revisions(1000, 0).unwrap_or_default();
    let mut csv_data = String::from("event_id,record_id,event_type,event_sequence,detected_at,observed_at,changed_fields,categories\n");
    for r in revs {
        let cats: Vec<&str> = r.revision_categories.iter().map(|c| c.as_str()).collect();
        csv_data.push_str(&format!(
            "{},{},{},{},{},{},{},\"{}\"\n",
            r.event_id,
            r.record_id,
            r.event_type.as_str(),
            r.event_sequence,
            r.detected_at,
            r.observed_at,
            r.changed_field_count,
            cats.join(",")
        ));
    }
    (
        [
            (axum::http::header::CONTENT_TYPE, "text/csv"),
            (
                axum::http::header::CONTENT_DISPOSITION,
                "attachment; filename=\"revisions.csv\"",
            ),
        ],
        csv_data,
    )
}

pub async fn export_comparison(State(_state): State<AppState>) -> impl IntoResponse {
    let csv_data = String::from("record_id,presence_in_a,presence_in_b,content_difference,classification_before,classification_after\n");
    (
        [
            (axum::http::header::CONTENT_TYPE, "text/csv"),
            (
                axum::http::header::CONTENT_DISPOSITION,
                "attachment; filename=\"comparison.csv\"",
            ),
        ],
        csv_data,
    )
}

pub async fn get_methodology(State(_state): State<AppState>) -> impl IntoResponse {
    let methodology = serde_json::json!({
        "product_name": "Crime Data Revision Observatory",
        "tagline": "Observe how public records evolve.",
        "timestamps": {
            "incident_date": "Incident occurrence time reported by law enforcement",
            "source_updated_at": "Source-reported last modification time in Socrata (updated_on)",
            "ingested_at": "Observatory ingestion time",
            "first_observed_at": "First time observatory witnessed this record identity",
            "last_observed_at": "Most recent time observatory witnessed this record state",
            "detected_at": "Time when revision was detected by the observatory",
            "reconciliation_confirmed_at": "Time when missing absence was confirmed across multiple scans"
        },
        "critical_limitations": [
            "Historical revision tracking begins when the observatory starts collecting data.",
            "Initial records represent a baseline, not newly reported crimes.",
            "Do not infer previous field values from updated_on.",
            "Multiple source modifications between runs may collapse into one observed change.",
            "An observed disappearance is not necessarily an official deletion.",
            "A classification change is not proof that the previous classification was incorrect.",
            "A record addition is not necessarily a newly occurring crime.",
            "Published crime records are not equivalent to convictions or verified criminal responsibility.",
            "Revision frequency is not inherently a measure of government misconduct."
        ]
    });
    (StatusCode::OK, Json(methodology))
}

pub async fn trigger_demo_seed(State(state): State<AppState>) -> impl IntoResponse {
    let mut simulator = source_socrata::SyntheticSimulator::new(42);
    let baseline = simulator.generate_baseline(200);

    // Run baseline bootstrap
    let _ = state.ingestion.run_bootstrap(&baseline);

    // Evolve round 1
    let round1 = simulator.evolve_step_1(&baseline);
    let _ = state.ingestion.run_incremental(&round1);

    // Evolve round 2
    let round2 = simulator.evolve_step_2(&round1);
    let _ = state.ingestion.run_incremental(&round2);

    // Evolve round 3
    let round3 = simulator.evolve_step_3(&round2, &baseline);
    let _ = state.ingestion.run_incremental(&round3);

    // Run reconciliation on round 3
    let current_vers = state.ingestion.get_current_versions();
    let _ = state.reconciliation.run_reconciliation(
        ReconciliationScope::Full,
        None,
        &round3,
        &current_vers,
    );

    (
        StatusCode::OK,
        Json(serde_json::json!({ "status": "DEMO_SEEDED", "records_count": round3.len() })),
    )
}
