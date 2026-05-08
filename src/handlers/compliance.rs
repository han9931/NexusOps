use axum::{
    extract::{Path, Query, State},
    Json,
};
use crate::models::api::{ApiResponse, EmptyData, PaginatedResponse};
use crate::models::compliance::{
    ComplianceResult, ComplianceRule, ComplianceSummary, CreateComplianceRuleRequest,
    RunComplianceRequest,
};
use crate::server::AppState;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct ComplianceListParams {
    page: Option<i64>,
    page_size: Option<i64>,
    device_id: Option<i64>,
}

// ── Compliance Rules ──

pub async fn list_compliance_rules(
    State(state): State<AppState>,
    Query(params): Query<ComplianceListParams>,
) -> Json<ApiResponse<PaginatedResponse<ComplianceRule>>> {
    let page = params.page.unwrap_or(1).max(1);
    let page_size = params.page_size.unwrap_or(20).max(1).min(100);
    let offset = (page - 1) * page_size;

    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let total: i64 = conn
        .query_row("SELECT COUNT(*) FROM compliance_rules", [], |row| row.get(0))
        .unwrap_or(0);

    let mut stmt = match conn.prepare(
        "SELECT id, name, description, category, rule_type, config_path, expected_value, severity, enabled, created_at
         FROM compliance_rules ORDER BY id LIMIT ?1 OFFSET ?2",
    ) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let rules: Vec<ComplianceRule> = match stmt.query_map(rusqlite::params![page_size, offset], |row| {
        Ok(ComplianceRule {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            category: row.get(3)?,
            rule_type: row.get(4)?,
            config_path: row.get(5)?,
            expected_value: row.get(6)?,
            severity: row.get(7)?,
            enabled: row.get::<_, i64>(8)? != 0,
            created_at: row.get(9)?,
        })
    }) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    Json(ApiResponse::ok(PaginatedResponse::new(
        rules, total, page, page_size,
    )))
}

pub async fn create_compliance_rule(
    State(state): State<AppState>,
    Json(req): Json<CreateComplianceRuleRequest>,
) -> Json<ApiResponse<ComplianceRule>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let desc = req.description.unwrap_or_default();
    let severity = req.severity.unwrap_or_else(|| "warning".to_string());
    let enabled = req.enabled.unwrap_or(true) as i64;

    match conn.execute(
        "INSERT INTO compliance_rules (name, description, category, rule_type, config_path, expected_value, severity, enabled)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![req.name, desc, req.category, req.rule_type, req.config_path, req.expected_value, severity, enabled],
    ) {
        Ok(_) => {}
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let id = conn.last_insert_rowid();

    match conn.query_row(
        "SELECT id, name, description, category, rule_type, config_path, expected_value, severity, enabled, created_at
         FROM compliance_rules WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(ComplianceRule {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                category: row.get(3)?,
                rule_type: row.get(4)?,
                config_path: row.get(5)?,
                expected_value: row.get(6)?,
                severity: row.get(7)?,
                enabled: row.get::<_, i64>(8)? != 0,
                created_at: row.get(9)?,
            })
        },
    ) {
        Ok(rule) => Json(ApiResponse::ok_msg("Compliance rule created", rule)),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}

pub async fn delete_compliance_rule(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<EmptyData>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };
    match conn.execute(
        "DELETE FROM compliance_rules WHERE id = ?1",
        rusqlite::params![id],
    ) {
        Ok(n) if n > 0 => Json(ApiResponse::ok_msg("Compliance rule deleted", EmptyData)),
        Ok(_) => Json(ApiResponse::not_found("Compliance rule not found")),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}

// ── Compliance Results ──

pub async fn list_compliance_results(
    State(state): State<AppState>,
    Query(params): Query<ComplianceListParams>,
) -> Json<ApiResponse<PaginatedResponse<ComplianceResult>>> {
    let page = params.page.unwrap_or(1).max(1);
    let page_size = params.page_size.unwrap_or(20).max(1).min(100);
    let offset = (page - 1) * page_size;

    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let (where_clause, total, filter_params): (String, i64, Vec<Box<dyn rusqlite::types::ToSql>>) =
        if let Some(did) = params.device_id {
            let total = conn
                .query_row(
                    "SELECT COUNT(*) FROM compliance_results WHERE device_id = ?1",
                    rusqlite::params![did],
                    |row| row.get(0),
                )
                .unwrap_or(0);
            (
                "WHERE cr.device_id = ?1".to_string(),
                total,
                vec![Box::new(did) as Box<dyn rusqlite::types::ToSql>],
            )
        } else {
            let total = conn
                .query_row("SELECT COUNT(*) FROM compliance_results", [], |row| {
                    row.get(0)
                })
                .unwrap_or(0);
            (String::new(), total, vec![])
        };

    let mut all_params = filter_params;
    all_params.push(Box::new(page_size));
    all_params.push(Box::new(offset));

    let sql = format!(
        "SELECT cr.id, cr.rule_id, cr.device_id,
                COALESCE(cr2.name, '') as rule_name,
                COALESCE(d.name, '') as device_name,
                cr.status, cr.actual_value, cr.message, cr.checked_at
         FROM compliance_results cr
         LEFT JOIN compliance_rules cr2 ON cr2.id = cr.rule_id
         LEFT JOIN devices d ON d.id = cr.device_id
         {}
         ORDER BY cr.checked_at DESC LIMIT ?{} OFFSET ?{}",
        where_clause,
        all_params.len() - 1,
        all_params.len(),
    );

    let mut stmt = match conn.prepare(&sql) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let results: Vec<ComplianceResult> = match stmt.query_map(
        rusqlite::params_from_iter(all_params.iter().map(|p| p.as_ref())),
        |row| {
            Ok(ComplianceResult {
                id: row.get(0)?,
                rule_id: row.get(1)?,
                device_id: row.get(2)?,
                rule_name: row.get(3)?,
                device_name: row.get(4)?,
                status: row.get(5)?,
                actual_value: row.get(6)?,
                message: row.get(7)?,
                checked_at: row.get(8)?,
            })
        },
    ) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    Json(ApiResponse::ok(PaginatedResponse::new(
        results, total, page, page_size,
    )))
}

pub async fn run_compliance_check(
    State(state): State<AppState>,
    Json(req): Json<RunComplianceRequest>,
) -> Json<ApiResponse<Vec<ComplianceResult>>> {
    let engine = state.compliance_engine();
    match engine.check_all(req.device_ids).await {
        Ok(results) => Json(ApiResponse::ok_msg("Compliance check completed", results)),
        Err(e) => Json(ApiResponse::internal_error(e)),
    }
}

pub async fn get_compliance_summary(
    State(state): State<AppState>,
) -> Json<ApiResponse<ComplianceSummary>> {
    let engine = state.compliance_engine();
    match engine.get_summary() {
        Ok(summary) => Json(ApiResponse::ok(summary)),
        Err(e) => Json(ApiResponse::internal_error(e)),
    }
}
