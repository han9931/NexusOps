use axum::{
    extract::{Path, State},
    Json,
};
use crate::models::api::ApiResponse;
use crate::services::snmp::{SnmpClient, SnmpInterfaceInfo, SnmpResourceInfo, SnmpSystemInfo};
use crate::server::AppState;

pub async fn poll_system(
    State(state): State<AppState>,
    Path(device_id): Path<i64>,
) -> Json<ApiResponse<SnmpSystemInfo>> {
    let client = SnmpClient::new(state.db.pool());
    match client.poll_device_system(device_id).await {
        Ok(info) => Json(ApiResponse::ok(info)),
        Err(e) => Json(ApiResponse::internal_error(e)),
    }
}

pub async fn poll_interfaces(
    State(state): State<AppState>,
    Path(device_id): Path<i64>,
) -> Json<ApiResponse<Vec<SnmpInterfaceInfo>>> {
    let client = SnmpClient::new(state.db.pool());
    match client.poll_device_interfaces(device_id).await {
        Ok(interfaces) => Json(ApiResponse::ok(interfaces)),
        Err(e) => Json(ApiResponse::internal_error(e)),
    }
}

pub async fn poll_resources(
    State(state): State<AppState>,
    Path(device_id): Path<i64>,
) -> Json<ApiResponse<SnmpResourceInfo>> {
    let client = SnmpClient::new(state.db.pool());
    match client.poll_device_resources(device_id).await {
        Ok(res) => Json(ApiResponse::ok(res)),
        Err(e) => Json(ApiResponse::internal_error(e)),
    }
}
