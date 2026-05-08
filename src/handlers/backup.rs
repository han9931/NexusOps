use axum::{
    extract::{Path, Query, State},
    Json,
};
use crate::models::api::{ApiResponse, EmptyData, PaginatedResponse};
use crate::models::backup::{BackupRequest, ConfigBackup};
use crate::server::AppState;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct BackupListParams {
    device_id: Option<i64>,
    page: Option<i64>,
    page_size: Option<i64>,
}

pub async fn list_backups(
    State(state): State<AppState>,
    Query(params): Query<BackupListParams>,
) -> Json<ApiResponse<PaginatedResponse<ConfigBackup>>> {
    let page = params.page.unwrap_or(1).max(1);
    let page_size = params.page_size.unwrap_or(20).max(1).min(100);
    let offset = (page - 1) * page_size;

    let backup_svc = state.backup_service();
    match backup_svc.list_backups(params.device_id, offset, page_size) {
        Ok((items, total)) => {
            Json(ApiResponse::ok(PaginatedResponse::new(items, total, page, page_size)))
        }
        Err(e) => Json(ApiResponse::internal_error(e)),
    }
}

pub async fn get_backup(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<ConfigBackup>> {
    let backup_svc = state.backup_service();
    match backup_svc.get_backup(id) {
        Ok(backup) => Json(ApiResponse::ok(backup)),
        Err(e) => Json(ApiResponse::not_found(e)),
    }
}

pub async fn create_backup(
    State(state): State<AppState>,
    Json(req): Json<BackupRequest>,
) -> Json<ApiResponse<ConfigBackup>> {
    let config_type = req.config_type.unwrap_or_else(|| "running".to_string());
    let backup_svc = state.backup_service();
    match backup_svc.backup_device(req.device_id, &config_type).await {
        Ok(backup) => Json(ApiResponse::ok_msg("Backup created", backup)),
        Err(e) => Json(ApiResponse::internal_error(e)),
    }
}
