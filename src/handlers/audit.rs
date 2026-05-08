use axum::{extract::State, Json, extract::Query};
use crate::server::AppState;
use crate::models::api::*;
use crate::models::audit::*;
use crate::models::dashboard::RecentActivity;
use uuid::Uuid;

pub async fn log_event(
    State(state): State<AppState>,
    Json(req): Json<AuditLog>,
) -> Json<ApiResponse<AuditLog>> {
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    let log = AuditLog {
        id: id.clone(),
        timestamp: now,
        ..req
    };

    let conn = state.db.lock();
    let details_json = serde_json::to_string(&log.details).unwrap_or_default();
    conn.execute(
        "INSERT INTO audit_log (id, event_type, resource_type, resource_id, action, user_id, username, details, ip_address, user_agent, timestamp, status) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        rusqlite::params![
            log.id, log.event_type, log.resource_type, log.resource_id, log.action,
            log.user_id, log.username, details_json, log.ip_address, log.user_agent,
            log.timestamp, log.status
        ],
    )
    .ok();

    Json(ApiResponse::ok(log))
}

pub async fn query_audit_logs(
    State(state): State<AppState>,
    Query(params): Query<AuditQuery>,
) -> Json<ApiResponse<Vec<AuditLog>>> {
    let conn = state.db.lock();
    let mut sql = "SELECT id, event_type, resource_type, resource_id, action, user_id, username, details, ip_address, user_agent, timestamp, status FROM audit_log WHERE 1=1".to_string();
    let mut param_values: Vec<String> = Vec::new();

    if let Some(ref et) = params.event_type {
        param_values.push(et.clone());
        sql.push_str(&format!(" AND event_type = ?{}", param_values.len()));
    }
    if let Some(ref rt) = params.resource_type {
        param_values.push(rt.clone());
        sql.push_str(&format!(" AND resource_type = ?{}", param_values.len()));
    }
    if let Some(ref uid) = params.user_id {
        param_values.push(uid.clone());
        sql.push_str(&format!(" AND user_id = ?{}", param_values.len()));
    }
    if let Some(ref action) = params.action {
        param_values.push(action.clone());
        sql.push_str(&format!(" AND action = ?{}", param_values.len()));
    }

    sql.push_str(" ORDER BY timestamp DESC LIMIT 100");

    let mut stmt = conn.prepare(&sql).unwrap();
    let param_refs: Vec<&dyn rusqlite::types::ToSql> = param_values.iter().map(|s| s as &dyn rusqlite::types::ToSql).collect();
    let logs: Vec<AuditLog> = stmt
        .query_map(param_refs.as_slice(), |row| {
            let details_str: String = row.get(7)?;
            Ok(AuditLog {
                id: row.get(0)?,
                event_type: row.get(1)?,
                resource_type: row.get(2)?,
                resource_id: row.get(3)?,
                action: row.get(4)?,
                user_id: row.get(5)?,
                username: row.get(6)?,
                details: serde_json::from_str(&details_str).unwrap_or_default(),
                ip_address: row.get(8)?,
                user_agent: row.get(9)?,
                timestamp: row.get(10)?,
                status: row.get(11)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::ok(logs))
}

pub async fn get_audit_summary(
    State(state): State<AppState>,
) -> Json<ApiResponse<AuditEventSummary>> {
    let conn = state.db.lock();

    let total: usize = conn
        .query_row("SELECT COUNT(*) FROM audit_log", [], |row| row.get(0))
        .unwrap_or(0);

    let mut stmt = conn
        .prepare("SELECT event_type, COUNT(*) as cnt FROM audit_log GROUP BY event_type ORDER BY cnt DESC")
        .unwrap();
    let events_by_type: Vec<EventTypeCount> = stmt
        .query_map([], |row| {
            Ok(EventTypeCount {
                event_type: row.get(0)?,
                count: row.get(1)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    let mut stmt2 = conn
        .prepare("SELECT username, COUNT(*) as cnt FROM audit_log GROUP BY username ORDER BY cnt DESC LIMIT 10")
        .unwrap();
    let events_by_user: Vec<UserEventCount> = stmt2
        .query_map([], |row| {
            Ok(UserEventCount {
                username: row.get(0)?,
                count: row.get(1)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::ok(AuditEventSummary {
        total_events: total,
        events_by_type,
        events_by_user,
    }))
}
