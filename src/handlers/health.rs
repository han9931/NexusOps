use axum::{extract::State, Json};
use crate::server::AppState;
use crate::models::{ApiResponse, HealthStatus, CODE_INTERNAL};
use std::time::Instant;

pub async fn health_check(
    State(state): State<AppState>,
) -> Json<ApiResponse<HealthStatus>> {
    let status = HealthStatus {
        status: "healthy".into(),
        version: "0.4.0".into(),
        uptime_seconds: state.start_time.elapsed().as_secs(),
    };
    Json(ApiResponse::ok(status))
}

pub async fn readiness_check(
    State(state): State<AppState>,
) -> Json<ApiResponse<HealthStatus>> {
    // Check database connectivity
    let db_ok = {
        let conn = state.db.lock();
        conn.execute_batch("SELECT 1").is_ok()
    };

    if db_ok {
        Json(ApiResponse::ok(HealthStatus {
            status: "ready".into(),
            version: "0.4.0".into(),
            uptime_seconds: state.start_time.elapsed().as_secs(),
        }))
    } else {
        Json(ApiResponse::err(CODE_INTERNAL, "Database not ready"))
    }
}
