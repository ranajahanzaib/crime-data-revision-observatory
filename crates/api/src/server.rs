//! Axum HTTP Server with CORS, tracing, and OpenAPI.

use axum::{
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::info;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::routes::*;
use crate::state::AppState;

#[derive(OpenApi)]
#[openapi(
    components(
        schemas(
            domain::OverviewKpi,
            domain::RevisionEvent,
            domain::RevisionEventType,
            domain::RevisionCategory,
            domain::ConfidenceStatus,
            domain::FieldDifference,
            domain::ChangeType,
            domain::NormalizedCrimeRecord,
            domain::RecordPresenceStatus,
            domain::ObservedRecordVersion,
            domain::SnapshotManifest,
            domain::SyncRun,
            domain::SyncRunType,
            domain::RunStatus,
            domain::ReconciliationRun,
            domain::ReconciliationScope,
            domain::FieldVolatilityMetric,
            domain::FieldValueTransition,
            domain::ClassificationTransition,
            domain::ClassificationMatrixCell,
            domain::LatencyDistribution,
            domain::LatencyBucket,
            domain::RevisionBatchCandidate,
            domain::GeographicAggregate,
            domain::SnapshotComparisonSummary,
            domain::StatisticalImpactCohortCell,
            domain::RevisionTimeSeriesPoint
        )
    ),
    tags(
        (name = "Revision Observatory", description = "Crime Data Revision Observatory Analytical REST API")
    )
)]
pub struct ApiDoc;

pub fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        // Health and readiness probes
        .route("/health", get(health_handler))
        .route("/ready", get(ready_handler))
        // API v1 analytical and operational routes
        .route("/api/v1/overview", get(get_overview))
        .route("/api/v1/coverage", get(get_coverage))
        .route("/api/v1/activity", get(get_activity))
        .route("/api/v1/revisions", get(list_revisions))
        .route("/api/v1/revisions/{event_id}", get(get_revision_by_id))
        .route(
            "/api/v1/revisions/timeseries",
            get(get_revisions_timeseries),
        )
        .route("/api/v1/revisions/batches", get(get_revision_batches))
        .route(
            "/api/v1/revisions/batches/{batch_id}",
            get(get_revision_batch_by_id),
        )
        .route("/api/v1/records", get(list_records))
        .route("/api/v1/records/{record_id}", get(get_record_by_id))
        .route(
            "/api/v1/records/{record_id}/history",
            get(get_record_history),
        )
        .route(
            "/api/v1/records/{record_id}/versions",
            get(get_record_versions),
        )
        .route("/api/v1/records/{record_id}/diff", get(get_record_diff))
        .route("/api/v1/fields", get(list_fields))
        .route("/api/v1/fields/{field_name}", get(get_field_by_name))
        .route(
            "/api/v1/fields/{field_name}/transitions",
            get(get_field_transitions),
        )
        .route(
            "/api/v1/classifications/transitions",
            get(get_classification_transitions),
        )
        .route(
            "/api/v1/classifications/matrix",
            get(get_classification_matrix),
        )
        .route(
            "/api/v1/latency/distribution",
            get(get_latency_distribution),
        )
        .route("/api/v1/latency/cohorts", get(get_latency_cohorts))
        .route("/api/v1/geography", get(get_geography))
        .route("/api/v1/geography/{area_id}", get(get_geography_by_id))
        .route("/api/v1/snapshots", get(list_snapshots))
        .route("/api/v1/snapshots/compare", get(compare_snapshots))
        .route(
            "/api/v1/snapshots/statistical-impact",
            get(get_statistical_impact),
        )
        .route("/api/v1/sync-runs", get(list_sync_runs))
        .route("/api/v1/sync-runs/{run_id}", get(get_sync_run_by_id))
        .route("/api/v1/reconciliations", get(list_reconciliations))
        .route(
            "/api/v1/reconciliations/{run_id}",
            get(get_reconciliation_by_id),
        )
        .route("/api/v1/datasets", get(get_dataset_catalog))
        .route("/api/v1/datasets/{dataset_id}", get(get_dataset_catalog))
        .route("/api/v1/schema/history", get(get_schema_history))
        .route("/api/v1/exports/revisions", get(export_revisions))
        .route("/api/v1/exports/comparison", get(export_comparison))
        .route("/api/v1/methodology", get(get_methodology))
        // Trigger action routes
        .route("/api/v1/demo/seed", post(trigger_demo_seed))
        // Swagger UI
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

pub async fn run_server(
    state: AppState,
    addr: SocketAddr,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let app = create_router(state);
    info!(%addr, "Observatory REST API listening");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
