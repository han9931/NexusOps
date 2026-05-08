use axum::{extract::State, Json};
use serde::Serialize;

use crate::models::api::ApiResponse;
use crate::server::AppState;

#[derive(Serialize)]
pub struct HealthData {
    status: String,
    version: String,
    uptime: String,
}

/// GET /api/health — returns server health status
pub async fn health_check(State(state): State<AppState>) -> Json<ApiResponse<HealthData>> {
    // Quick DB check
    let db_ok = match state.db.lock() {
        Ok(conn) => conn
            .query_row("SELECT 1", [], |_| Ok(()))
            .is_ok(),
        Err(_) => false,
    };

    let status = if db_ok { "healthy" } else { "degraded" };

    Json(ApiResponse::ok(HealthData {
        status: status.to_string(),
        version: "0.1.0".to_string(),
        uptime: "running".to_string(),
    }))
}
