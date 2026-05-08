use axum::{extract::State, Json, extract::Query};
use crate::server::AppState;
use crate::models::api::*;
use crate::models::dashboard::*;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct ActivityParams {
    pub limit: Option<usize>,
}

pub async fn get_dashboard_summary(
    State(state): State<AppState>,
) -> Json<ApiResponse<DashboardSummary>> {
    let summary = state.dashboard_service.get_summary(
        &state.plugin_registry,
        &state.pipeline_engine,
        &state.notification_manager,
        &state.auth_engine,
    ).await;
    Json(ApiResponse::ok(summary))
}

pub async fn get_dashboard_metrics(
    State(state): State<AppState>,
) -> Json<ApiResponse<DashboardMetrics>> {
    let metrics = state.dashboard_service.get_metrics().await;
    Json(ApiResponse::ok(metrics))
}

pub async fn get_recent_activity(
    State(state): State<AppState>,
    Query(params): Query<ActivityParams>,
) -> Json<ApiResponse<RecentActivity>> {
    let activity = state.dashboard_service.get_recent_activity(params.limit).await;
    Json(ApiResponse::ok(activity))
}

pub async fn get_dashboard_layout(
    State(state): State<AppState>,
) -> Json<ApiResponse<DashboardLayout>> {
    let layout = state.dashboard_service.get_layout().await;
    Json(ApiResponse::ok(layout))
}
