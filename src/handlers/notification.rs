use axum::{extract::State, Json, extract::Query};
use crate::server::AppState;
use crate::models::api::*;
use crate::models::notification::*;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct NotificationHistoryParams {
    pub channel: Option<String>,
    pub limit: Option<usize>,
}

pub async fn send_notification(
    State(state): State<AppState>,
    Json(req): Json<NotificationRequest>,
) -> Json<ApiResponse<NotificationResult>> {
    let result = state.notification_manager.send(req).await;
    Json(ApiResponse::ok(result))
}

pub async fn get_notification_history(
    State(state): State<AppState>,
    Query(params): Query<NotificationHistoryParams>,
) -> Json<ApiResponse<NotificationHistory>> {
    let history = state.notification_manager
        .get_history(params.channel.as_deref(), params.limit)
        .await;
    Json(ApiResponse::ok(history))
}

pub async fn get_channels(
    State(state): State<AppState>,
) -> Json<ApiResponse<NotificationChannels>> {
    let channels = state.notification_manager.get_channels().await;
    Json(ApiResponse::ok(channels))
}
