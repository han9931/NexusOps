use axum::{extract::State, Json};
use crate::db::DbPool;
use crate::models::api::ApiResponse;
use serde_json::json;

pub async fn health_check(State(_pool): State<DbPool>) -> Json<ApiResponse<serde_json::Value>> {
    Json(ApiResponse::success(json!({
        "status": "ok",
        "service": "nexus-ops-stage3",
        "version": "0.3.0",
        "timestamp": chrono::Utc::now().to_rfc3339()
    })))
}

pub async fn version(State(_pool): State<DbPool>) -> Json<ApiResponse<serde_json::Value>> {
    Json(ApiResponse::success(json!({
        "version": "0.3.0",
        "stage": 3,
        "features": [
            "config_template_engine",
            "cron_scheduler",
            "bgp_monitor",
            "wireless_manager",
            "workflow_engine",
            "report_engine",
            "diag_tools",
            "datacenter_3d"
        ]
    })))
}
