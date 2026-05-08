use axum::{
    extract::{Query, State},
    Json,
};
use crate::models::api::{ApiResponse, PaginatedResponse};
use crate::models::syslog::SyslogEntry;
use crate::server::AppState;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct SyslogListParams {
    page: Option<i64>,
    page_size: Option<i64>,
    severity: Option<String>,
    source_ip: Option<String>,
    search: Option<String>,
}

pub async fn list_syslog(
    State(state): State<AppState>,
    Query(params): Query<SyslogListParams>,
) -> Json<ApiResponse<PaginatedResponse<SyslogEntry>>> {
    let page = params.page.unwrap_or(1).max(1);
    let page_size = params.page_size.unwrap_or(50).max(1).min(200);
    let offset = (page - 1) * page_size;

    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let mut conditions: Vec<String> = Vec::new();
    let mut filter_params: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(ref s) = params.severity {
        let idx = filter_params.len() + 1;
        conditions.push(format!("severity = ?{}", idx));
        filter_params.push(Box::new(s.clone()));
    }
    if let Some(ref ip) = params.source_ip {
        let idx = filter_params.len() + 1;
        conditions.push(format!("source_ip = ?{}", idx));
        filter_params.push(Box::new(ip.clone()));
    }
    if let Some(ref q) = params.search {
        let idx = filter_params.len() + 1;
        conditions.push(format!("message LIKE ?{}", idx));
        filter_params.push(Box::new(format!("%{}%", q)));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let total_sql = format!("SELECT COUNT(*) FROM syslog_entries {}", where_clause);
    let total: i64 = conn
        .query_row(
            &total_sql,
            rusqlite::params_from_iter(filter_params.iter().map(|p| p.as_ref())),
            |row| row.get(0),
        )
        .unwrap_or(0);

    let mut all_params = filter_params;
    all_params.push(Box::new(page_size));
    all_params.push(Box::new(offset));

    let query_sql = format!(
        "SELECT id, source_ip, facility, severity, timestamp, message, parsed_data
         FROM syslog_entries {}
         ORDER BY id DESC LIMIT ?{} OFFSET ?{}",
        where_clause,
        all_params.len() - 1,
        all_params.len(),
    );

    let mut stmt = match conn.prepare(&query_sql) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let entries: Vec<SyslogEntry> = match stmt.query_map(
        rusqlite::params_from_iter(all_params.iter().map(|p| p.as_ref())),
        |row| {
            Ok(SyslogEntry {
                id: row.get(0)?,
                source_ip: row.get(1)?,
                facility: row.get(2)?,
                severity: row.get(3)?,
                timestamp: row.get(4)?,
                message: row.get(5)?,
                parsed_data: row.get(6)?,
            })
        },
    ) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    Json(ApiResponse::ok(PaginatedResponse::new(
        entries, total, page, page_size,
    )))
}

pub async fn delete_syslog(
    State(state): State<AppState>,
) -> Json<ApiResponse<crate::models::api::EmptyData>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };
    match conn.execute("DELETE FROM syslog_entries", []) {
        Ok(n) => Json(ApiResponse::ok_msg(format!("{} entries cleared", n), crate::models::api::EmptyData)),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}
