use axum::{
    extract::{Path, Query, State},
    Json,
};
use crate::models::alert::{
    Alert, AlertAcknowledgeRequest, AlertRule, AlertStats, CreateAlertRuleRequest, SeverityCount,
    UpdateAlertRuleRequest,
};
use crate::models::api::{ApiResponse, EmptyData, PaginatedResponse};
use crate::server::AppState;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct AlertListParams {
    page: Option<i64>,
    page_size: Option<i64>,
    status: Option<String>,
    severity: Option<String>,
    device_id: Option<i64>,
}

// ── Alert Rules ──

pub async fn list_alert_rules(
    State(state): State<AppState>,
    Query(params): Query<AlertListParams>,
) -> Json<ApiResponse<PaginatedResponse<AlertRule>>> {
    let page = params.page.unwrap_or(1).max(1);
    let page_size = params.page_size.unwrap_or(20).max(1).min(100);
    let offset = (page - 1) * page_size;

    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let total: i64 = conn
        .query_row("SELECT COUNT(*) FROM alert_rules", [], |row| row.get(0))
        .unwrap_or(0);

    let mut stmt = match conn.prepare(
        "SELECT id, name, description, metric_type, condition, severity, enabled, cooldown_seconds, notify_channels, created_at
         FROM alert_rules ORDER BY id LIMIT ?1 OFFSET ?2",
    ) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let rules: Vec<AlertRule> = match stmt.query_map(rusqlite::params![page_size, offset], |row| {
        Ok(AlertRule {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            metric_type: row.get(3)?,
            condition: row.get(4)?,
            severity: row.get(5)?,
            enabled: row.get::<_, i64>(6)? != 0,
            cooldown_seconds: row.get(7)?,
            notify_channels: row.get(8)?,
            created_at: row.get(9)?,
        })
    }) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    Json(ApiResponse::ok(PaginatedResponse::new(
        rules,
        total,
        page,
        page_size,
    )))
}

pub async fn create_alert_rule(
    State(state): State<AppState>,
    Json(req): Json<CreateAlertRuleRequest>,
) -> Json<ApiResponse<AlertRule>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let desc = req.description.unwrap_or_default();
    let severity = req.severity.unwrap_or_else(|| "warning".to_string());
    let enabled = req.enabled.unwrap_or(true) as i64;
    let cooldown = req.cooldown_seconds.unwrap_or(300);
    let channels = req.notify_channels.unwrap_or_else(|| "[]".to_string());

    match conn.execute(
        "INSERT INTO alert_rules (name, description, metric_type, condition, severity, enabled, cooldown_seconds, notify_channels)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![req.name, desc, req.metric_type, req.condition, severity, enabled, cooldown, channels],
    ) {
        Ok(_) => {}
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let id = conn.last_insert_rowid();

    match conn.query_row(
        "SELECT id, name, description, metric_type, condition, severity, enabled, cooldown_seconds, notify_channels, created_at
         FROM alert_rules WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(AlertRule {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                metric_type: row.get(3)?,
                condition: row.get(4)?,
                severity: row.get(5)?,
                enabled: row.get::<_, i64>(6)? != 0,
                cooldown_seconds: row.get(7)?,
                notify_channels: row.get(8)?,
                created_at: row.get(9)?,
            })
        },
    ) {
        Ok(rule) => Json(ApiResponse::ok_msg("Alert rule created", rule)),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}

pub async fn update_alert_rule(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateAlertRuleRequest>,
) -> Json<ApiResponse<AlertRule>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let mut sets: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
    let mut idx = 1;

    macro_rules! add_field {
        ($field:expr, $val:expr) => {
            if let Some(v) = $val {
                sets.push(format!("{} = ?{}", $field, idx));
                params.push(Box::new(v.clone()));
                idx += 1;
            }
        };
    }

    add_field!("name", req.name);
    add_field!("description", req.description);
    add_field!("metric_type", req.metric_type);
    add_field!("condition", req.condition);
    add_field!("severity", req.severity);
    add_field!("notify_channels", req.notify_channels);

    if let Some(v) = req.enabled {
        sets.push(format!("enabled = ?{}", idx));
        params.push(Box::new(v as i64));
        idx += 1;
    }
    if let Some(v) = req.cooldown_seconds {
        sets.push(format!("cooldown_seconds = ?{}", idx));
        params.push(Box::new(v));
        idx += 1;
    }

    if sets.is_empty() {
        drop(conn);
        // Just return current rule
        let state_clone = State(state);
        let conn = match state_clone.db.conn_lock() {
            Ok(c) => c,
            Err(e) => return Json(ApiResponse::internal_error(e)),
        };
        match conn.query_row(
            "SELECT id, name, description, metric_type, condition, severity, enabled, cooldown_seconds, notify_channels, created_at
             FROM alert_rules WHERE id = ?1",
            rusqlite::params![id],
            |row| {
                Ok(AlertRule {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    metric_type: row.get(3)?,
                    condition: row.get(4)?,
                    severity: row.get(5)?,
                    enabled: row.get::<_, i64>(6)? != 0,
                    cooldown_seconds: row.get(7)?,
                    notify_channels: row.get(8)?,
                    created_at: row.get(9)?,
                })
            },
        ) {
            Ok(rule) => return Json(ApiResponse::ok(rule)),
            Err(_) => return Json(ApiResponse::not_found("Alert rule not found")),
        }
    }

    let sql = format!(
        "UPDATE alert_rules SET {} WHERE id = ?{}",
        sets.join(", "),
        idx
    );
    params.push(Box::new(id));

    match conn.execute(
        &sql,
        rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
    ) {
        Ok(_) => {}
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    match conn.query_row(
        "SELECT id, name, description, metric_type, condition, severity, enabled, cooldown_seconds, notify_channels, created_at
         FROM alert_rules WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(AlertRule {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                metric_type: row.get(3)?,
                condition: row.get(4)?,
                severity: row.get(5)?,
                enabled: row.get::<_, i64>(6)? != 0,
                cooldown_seconds: row.get(7)?,
                notify_channels: row.get(8)?,
                created_at: row.get(9)?,
            })
        },
    ) {
        Ok(rule) => Json(ApiResponse::ok_msg("Alert rule updated", rule)),
        Err(_) => Json(ApiResponse::not_found("Alert rule not found")),
    }
}

pub async fn delete_alert_rule(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<EmptyData>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };
    match conn.execute("DELETE FROM alert_rules WHERE id = ?1", rusqlite::params![id]) {
        Ok(n) if n > 0 => Json(ApiResponse::ok_msg("Alert rule deleted", EmptyData)),
        Ok(_) => Json(ApiResponse::not_found("Alert rule not found")),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}

// ── Alerts ──

pub async fn list_alerts(
    State(state): State<AppState>,
    Query(params): Query<AlertListParams>,
) -> Json<ApiResponse<PaginatedResponse<Alert>>> {
    let page = params.page.unwrap_or(1).max(1);
    let page_size = params.page_size.unwrap_or(20).max(1).min(100);
    let offset = (page - 1) * page_size;

    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    // Build filter clauses
    let mut conditions: Vec<String> = Vec::new();
    let mut filter_params: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(ref s) = params.status {
        conditions.push(format!("a.status = ?{}", filter_params.len() + 1));
        filter_params.push(Box::new(s.clone()));
    }
    if let Some(ref s) = params.severity {
        conditions.push(format!("a.severity = ?{}", filter_params.len() + 1));
        filter_params.push(Box::new(s.clone()));
    }
    if let Some(did) = params.device_id {
        conditions.push(format!("a.device_id = ?{}", filter_params.len() + 1));
        filter_params.push(Box::new(did));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let total_sql = format!("SELECT COUNT(*) FROM alerts a {}", where_clause);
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
        "SELECT a.id, a.rule_id, a.device_id,
                COALESCE(ar.name, '') as rule_name,
                COALESCE(d.name, '') as device_name,
                a.severity, a.message, a.status, a.triggered_at, a.resolved_at,
                a.acknowledged_by, a.acknowledged_at
         FROM alerts a
         LEFT JOIN alert_rules ar ON ar.id = a.rule_id
         LEFT JOIN devices d ON d.id = a.device_id
         {}
         ORDER BY a.triggered_at DESC LIMIT ?{} OFFSET ?{}",
        where_clause,
        all_params.len() - 1,
        all_params.len(),
    );

    let mut stmt = match conn.prepare(&query_sql) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let alerts: Vec<Alert> = match stmt.query_map(
        rusqlite::params_from_iter(all_params.iter().map(|p| p.as_ref())),
        |row| {
            Ok(Alert {
                id: row.get(0)?,
                rule_id: row.get(1)?,
                device_id: row.get(2)?,
                rule_name: row.get(3)?,
                device_name: row.get(4)?,
                severity: row.get(5)?,
                message: row.get(6)?,
                status: row.get(7)?,
                triggered_at: row.get(8)?,
                resolved_at: row.get(9)?,
                acknowledged_by: row.get(10)?,
                acknowledged_at: row.get(11)?,
            })
        },
    ) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    Json(ApiResponse::ok(PaginatedResponse::new(
        alerts, total, page, page_size,
    )))
}

pub async fn acknowledge_alert(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(req): Json<AlertAcknowledgeRequest>,
) -> Json<ApiResponse<EmptyData>> {
    let engine = state.alert_engine();
    match engine.acknowledge_alert(id, &req.acknowledged_by) {
        Ok(()) => Json(ApiResponse::ok_msg("Alert acknowledged", EmptyData)),
        Err(e) => Json(ApiResponse::bad_request(e)),
    }
}

pub async fn resolve_alert(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<EmptyData>> {
    let engine = state.alert_engine();
    match engine.resolve_alert(id) {
        Ok(()) => Json(ApiResponse::ok_msg("Alert resolved", EmptyData)),
        Err(e) => Json(ApiResponse::bad_request(e)),
    }
}

pub async fn get_alert_stats(
    State(state): State<AppState>,
) -> Json<ApiResponse<AlertStats>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let total: i64 = conn
        .query_row("SELECT COUNT(*) FROM alerts", [], |row| row.get(0))
        .unwrap_or(0);
    let firing: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM alerts WHERE status = 'firing'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    let acknowledged: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM alerts WHERE status = 'acknowledged'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    let resolved: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM alerts WHERE status = 'resolved'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let mut stmt = match conn.prepare(
        "SELECT severity, COUNT(*) as cnt FROM alerts GROUP BY severity",
    ) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let by_severity: Vec<SeverityCount> = match stmt.query_map([], |row| {
        Ok(SeverityCount {
            severity: row.get(0)?,
            count: row.get(1)?,
        })
    }) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(_) => vec![],
    };

    Json(ApiResponse::ok(AlertStats {
        total,
        firing,
        acknowledged,
        resolved,
        by_severity,
    }))
}
