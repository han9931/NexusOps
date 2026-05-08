use axum::{
    extract::{Path, Query, State},
    Json,
};
use crate::models::api::{ApiResponse, PaginatedResponse};
use crate::models::batch::{BatchTask, BatchTaskDetail, CreateBatchTaskRequest};
use crate::server::AppState;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct BatchListParams {
    page: Option<i64>,
    page_size: Option<i64>,
}

pub async fn list_batch_tasks(
    State(state): State<AppState>,
    Query(params): Query<BatchListParams>,
) -> Json<ApiResponse<PaginatedResponse<BatchTask>>> {
    let page = params.page.unwrap_or(1).max(1);
    let page_size = params.page_size.unwrap_or(20).max(1).min(100);
    let offset = (page - 1) * page_size;

    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let total: i64 = conn
        .query_row("SELECT COUNT(*) FROM batch_tasks", [], |row| row.get(0))
        .unwrap_or(0);

    let mut stmt = match conn.prepare(
        "SELECT id, name, task_type, target_devices, params, status, total, completed, failed, result,
                created_at, started_at, completed_at
         FROM batch_tasks ORDER BY id DESC LIMIT ?1 OFFSET ?2",
    ) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let tasks: Vec<BatchTask> = match stmt.query_map(rusqlite::params![page_size, offset], |row| {
        Ok(BatchTask {
            id: row.get(0)?,
            name: row.get(1)?,
            task_type: row.get(2)?,
            target_devices: row.get(3)?,
            params: row.get(4)?,
            status: row.get(5)?,
            total: row.get(6)?,
            completed: row.get(7)?,
            failed: row.get(8)?,
            result: row.get(9)?,
            created_at: row.get(10)?,
            started_at: row.get(11)?,
            completed_at: row.get(12)?,
        })
    }) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    Json(ApiResponse::ok(PaginatedResponse::new(
        tasks, total, page, page_size,
    )))
}

pub async fn get_batch_task(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<BatchTaskDetail>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    match conn.query_row(
        "SELECT id, name, task_type, target_devices, params, status, total, completed, failed, result,
                created_at, started_at, completed_at
         FROM batch_tasks WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(BatchTask {
                id: row.get(0)?,
                name: row.get(1)?,
                task_type: row.get(2)?,
                target_devices: row.get(3)?,
                params: row.get(4)?,
                status: row.get(5)?,
                total: row.get(6)?,
                completed: row.get(7)?,
                failed: row.get(8)?,
                result: row.get(9)?,
                created_at: row.get(10)?,
                started_at: row.get(11)?,
                completed_at: row.get(12)?,
            })
        },
    ) {
        Ok(task) => {
            let total = task.total.max(1);
            let progress = ((task.completed + task.failed) as f64 / total as f64 * 100.0).min(100.0);
            Json(ApiResponse::ok(BatchTaskDetail {
                task,
                progress_pct: (progress * 10.0).round() / 10.0,
            }))
        }
        Err(_) => Json(ApiResponse::not_found("Batch task not found")),
    }
}

pub async fn create_batch_task(
    State(state): State<AppState>,
    Json(req): Json<CreateBatchTaskRequest>,
) -> Json<ApiResponse<BatchTask>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let target_devices_json =
        serde_json::to_string(&req.target_devices).unwrap_or_else(|_| "[]".to_string());
    let params = req.params.unwrap_or_else(|| "{}".to_string());
    let total = req.target_devices.len() as i64;

    match conn.execute(
        "INSERT INTO batch_tasks (name, task_type, target_devices, params, total)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![req.name, req.task_type, target_devices_json, params, total],
    ) {
        Ok(_) => {}
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let id = conn.last_insert_rowid();

    match conn.query_row(
        "SELECT id, name, task_type, target_devices, params, status, total, completed, failed, result,
                created_at, started_at, completed_at
         FROM batch_tasks WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(BatchTask {
                id: row.get(0)?,
                name: row.get(1)?,
                task_type: row.get(2)?,
                target_devices: row.get(3)?,
                params: row.get(4)?,
                status: row.get(5)?,
                total: row.get(6)?,
                completed: row.get(7)?,
                failed: row.get(8)?,
                result: row.get(9)?,
                created_at: row.get(10)?,
                started_at: row.get(11)?,
                completed_at: row.get(12)?,
            })
        },
    ) {
        Ok(task) => {
            // Spawn async execution with cloned Arc<BatchExecutor>
            let executor = state.batch_executor.clone();
            drop(conn);
            tokio::spawn(async move {
                if let Err(e) = executor.execute(id).await {
                    tracing::error!("Batch task {} execution error: {}", id, e);
                }
            });
            Json(ApiResponse::ok_msg("Batch task created and started", task))
        }
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}

pub async fn delete_batch_task(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<crate::models::api::EmptyData>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };
    match conn.execute("DELETE FROM batch_tasks WHERE id = ?1", rusqlite::params![id]) {
        Ok(n) if n > 0 => Json(ApiResponse::ok_msg("Batch task deleted", crate::models::api::EmptyData)),
        Ok(_) => Json(ApiResponse::not_found("Batch task not found")),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}
