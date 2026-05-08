use axum::{extract::State, Json};
use crate::models::api::{ApiResponse, EmptyData};
use crate::server::AppState;

pub async fn health_check() -> Json<ApiResponse<EmptyData>> {
    Json(ApiResponse::ok(EmptyData))
}

pub async fn db_health(
    State(state): State<AppState>,
) -> Json<ApiResponse<EmptyData>> {
    match state.db.conn_lock() {
        Ok(conn) => {
            match conn.query_row("SELECT 1", [], |_| Ok(())) {
                Ok(_) => Json(ApiResponse::ok(EmptyData)),
                Err(e) => Json(ApiResponse::internal_error(format!("DB query failed: {}", e))),
            }
        }
        Err(e) => Json(ApiResponse::internal_error(e)),
    }
}
