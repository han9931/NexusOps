use axum::{
    extract::{Path, Query, State},
    Json,
};
use crate::models::api::ApiResponse;
use crate::models::resource::{ResourceHistory, ResourceSnapshot};
use crate::server::AppState;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct ResourceListParams {
    page: Option<i64>,
    page_size: Option<i64>,
    device_id: Option<i64>,
    hours: Option<i64>,
}

pub async fn list_resource_snapshots(
    State(state): State<AppState>,
    Query(params): Query<ResourceListParams>,
) -> Json<ApiResponse<Vec<ResourceSnapshot>>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let hours = params.hours.unwrap_or(24);
    let limit = params.page_size.unwrap_or(100).min(500);

    let (where_clause, query_params): (String, Vec<Box<dyn rusqlite::types::ToSql>>) =
        if let Some(did) = params.device_id {
            (
                "WHERE rs.device_id = ?1 AND rs.collected_at > datetime('now', ?2)".to_string(),
                vec![
                    Box::new(did) as Box<dyn rusqlite::types::ToSql>,
                    Box::new(format!("-{} hours", hours)) as Box<dyn rusqlite::types::ToSql>,
                ],
            )
        } else {
            (
                "WHERE rs.collected_at > datetime('now', ?1)".to_string(),
                vec![Box::new(format!("-{} hours", hours)) as Box<dyn rusqlite::types::ToSql>],
            )
        };

    let sql = format!(
        "SELECT rs.id, rs.device_id, COALESCE(d.name, '') as device_name,
                rs.cpu_percent, rs.memory_percent, rs.disk_percent,
                rs.uptime_seconds, rs.interfaces_data, rs.collected_at
         FROM resource_snapshots rs
         LEFT JOIN devices d ON d.id = rs.device_id
         {}
         ORDER BY rs.collected_at DESC LIMIT ?{}",
        where_clause,
        query_params.len() + 1,
    );

    let mut all_params = query_params;
    all_params.push(Box::new(limit));

    let mut stmt = match conn.prepare(&sql) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let snapshots: Vec<ResourceSnapshot> = match stmt.query_map(
        rusqlite::params_from_iter(all_params.iter().map(|p| p.as_ref())),
        |row| {
            Ok(ResourceSnapshot {
                id: row.get(0)?,
                device_id: row.get(1)?,
                device_name: row.get(2)?,
                cpu_percent: row.get(3)?,
                memory_percent: row.get(4)?,
                disk_percent: row.get(5)?,
                uptime_seconds: row.get(6)?,
                interfaces_data: row.get(7)?,
                collected_at: row.get(8)?,
            })
        },
    ) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    Json(ApiResponse::ok(snapshots))
}

pub async fn get_device_resource_history(
    State(state): State<AppState>,
    Path(device_id): Path<i64>,
    Query(params): Query<ResourceListParams>,
) -> Json<ApiResponse<ResourceHistory>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let device_name: String = conn
        .query_row(
            "SELECT name FROM devices WHERE id = ?1",
            rusqlite::params![device_id],
            |row| row.get(0),
        )
        .unwrap_or_default();

    let hours = params.hours.unwrap_or(24);
    let limit = params.page_size.unwrap_or(200).min(1000);

    let mut stmt = match conn.prepare(
        "SELECT id, device_id, cpu_percent, memory_percent, disk_percent, uptime_seconds, interfaces_data, collected_at
         FROM resource_snapshots
         WHERE device_id = ?1 AND collected_at > datetime('now', ?2)
         ORDER BY collected_at ASC LIMIT ?3",
    ) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let snapshots: Vec<ResourceSnapshot> = match stmt.query_map(
        rusqlite::params![device_id, format!("-{} hours", hours), limit],
        |row| {
            Ok(ResourceSnapshot {
                id: row.get(0)?,
                device_id: row.get(1)?,
                device_name: device_name.clone(),
                cpu_percent: row.get(2)?,
                memory_percent: row.get(3)?,
                disk_percent: row.get(4)?,
                uptime_seconds: row.get(5)?,
                interfaces_data: row.get(6)?,
                collected_at: row.get(7)?,
            })
        },
    ) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let count = snapshots.len() as f64;
    let (sum_cpu, sum_mem, max_cpu, max_mem) = snapshots.iter().fold(
        (0.0, 0.0, 0.0f64, 0.0f64),
        |(sc, sm, mc, mm), s| {
            (
                sc + s.cpu_percent,
                sm + s.memory_percent,
                mc.max(s.cpu_percent),
                mm.max(s.memory_percent),
            )
        },
    );

    let history = ResourceHistory {
        device_id,
        device_name,
        snapshots,
        avg_cpu: if count > 0.0 { (sum_cpu / count * 10.0).round() / 10.0 } else { 0.0 },
        avg_memory: if count > 0.0 { (sum_mem / count * 10.0).round() / 10.0 } else { 0.0 },
        max_cpu: (max_cpu * 10.0).round() / 10.0,
        max_memory: (max_mem * 10.0).round() / 10.0,
    };

    Json(ApiResponse::ok(history))
}
