use axum::{extract::State, Json};
use crate::server::AppState;
use crate::models::api::*;
use crate::models::forecast::*;
use crate::models::alert_corr::*;
use crate::models::config_gen::*;
use crate::models::remediation::*;

// ===== Forecast Handlers =====

pub async fn create_forecast(
    State(state): State<AppState>,
    Json(req): Json<ForecastRequest>,
) -> Json<ApiResponse<ForecastResult>> {
    let result = state.forecaster.forecast(req).await;
    Json(ApiResponse::ok(result))
}

pub async fn ingest_metric(
    State(state): State<AppState>,
    Json(req): Json<MetricIngestRequest>,
) -> Json<ApiResponse<MetricPoint>> {
    match state.forecaster.ingest_metric(req).await {
        Ok(point) => Json(ApiResponse::ok(point)),
        Err(e) => Json(ApiResponse::err(CODE_INTERNAL, e)),
    }
}

pub async fn get_metric_history(
    State(state): State<AppState>,
    axum::extract::Path(metric_name): axum::extract::Path<String>,
) -> Json<ApiResponse<MetricHistory>> {
    let history = state.forecaster.get_metric_history(&metric_name, None, 168).await;
    Json(ApiResponse::ok(history))
}

// ===== Alert Correlation Handlers =====

pub async fn ingest_alert(
    State(state): State<AppState>,
    Json(req): Json<AlertIngestRequest>,
) -> Json<ApiResponse<Alert>> {
    match state.alert_correlator.ingest(req).await {
        Ok(alert) => Json(ApiResponse::ok(alert)),
        Err(e) => Json(ApiResponse::err(CODE_INTERNAL, e)),
    }
}

pub async fn correlate_alerts(
    State(state): State<AppState>,
    Json(req): Json<CorrelationRequest>,
) -> Json<ApiResponse<CorrelationResult>> {
    let result = state.alert_correlator.correlate(req).await;
    Json(ApiResponse::ok(result))
}

pub async fn get_alerts(
    State(state): State<AppState>,
) -> Json<ApiResponse<Vec<Alert>>> {
    let alerts = state.alert_correlator.get_alerts().await;
    Json(ApiResponse::ok(alerts))
}

// ===== Config Generator Handlers =====

pub async fn generate_config(
    State(state): State<AppState>,
    Json(req): Json<ConfigGenRequest>,
) -> Json<ApiResponse<ConfigGenResult>> {
    let result = state.config_generator.generate(req).await;
    Json(ApiResponse::ok(result))
}

pub async fn get_config_templates(
    State(state): State<AppState>,
) -> Json<ApiResponse<Vec<ConfigTemplate>>> {
    let templates = state.config_generator.get_templates().await;
    Json(ApiResponse::ok(templates))
}

// ===== Remediation Handlers =====

pub async fn generate_remediation_plan(
    State(state): State<AppState>,
    Json(req): Json<RemediationRequest>,
) -> Json<ApiResponse<RemediationPlan>> {
    let plan = state.remediation_engine.generate_plan(req).await;
    Json(ApiResponse::ok(plan))
}

pub async fn execute_remediation(
    State(state): State<AppState>,
    Json(req): Json<RemediationRequest>,
) -> Json<ApiResponse<RemediationResult>> {
    let plan = state.remediation_engine.generate_plan(req).await;
    let result = state.remediation_engine.execute_plan(&plan).await;
    Json(ApiResponse::ok(result))
}

pub async fn get_remediation_history(
    State(state): State<AppState>,
) -> Json<ApiResponse<RemediationHistory>> {
    let history = state.remediation_engine.get_history().await;
    Json(ApiResponse::ok(history))
}
