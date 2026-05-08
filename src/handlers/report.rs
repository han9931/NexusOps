use axum::{
    extract::{Path, State},
    Json,
};
use crate::db::DbPool;
use crate::models::api::ApiResponse;
use crate::models::report::{GenerateReportRequest, GeneratedReport, ReportTemplate};
use crate::services::report_engine::ReportEngine;

pub async fn list_templates(
    State(pool): State<DbPool>,
) -> Json<ApiResponse<Vec<ReportTemplate>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, name, description, template_html, data_sources, schedule_cron, created_at
             FROM report_templates ORDER BY id DESC",
        )
        .unwrap();

    let templates: Vec<ReportTemplate> = stmt
        .query_map([], |row| {
            Ok(ReportTemplate {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                description: row.get(2)?,
                template_html: row.get(3)?,
                data_sources: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                schedule_cron: row.get(5)?,
                created_at: row.get(6)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(templates))
}

pub async fn get_template(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<ReportTemplate>> {
    let conn = pool.lock().unwrap();
    let result = conn.query_row(
        "SELECT id, name, description, template_html, data_sources, schedule_cron, created_at
         FROM report_templates WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(ReportTemplate {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                description: row.get(2)?,
                template_html: row.get(3)?,
                data_sources: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                schedule_cron: row.get(5)?,
                created_at: row.get(6)?,
            })
        },
    );

    match result {
        Ok(t) => Json(ApiResponse::success(t)),
        Err(_) => Json(ApiResponse::err(404, "Report template not found")),
    }
}

pub async fn create_template(
    State(pool): State<DbPool>,
    Json(body): Json<ReportTemplate>,
) -> Json<ApiResponse<ReportTemplate>> {
    let id = {
        let conn = pool.lock().unwrap();
        let ds_json = body.data_sources.to_string();
        let result = conn.execute(
            "INSERT INTO report_templates (name, description, template_html, data_sources, schedule_cron)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                body.name,
                body.description,
                body.template_html,
                ds_json,
                body.schedule_cron,
            ],
        );

        match result {
            Ok(_) => conn.last_insert_rowid(),
            Err(e) => {
                return Json(ApiResponse::err(500, &format!("Create failed: {}", e)));
            }
        }
    };

    get_template(State(pool), Path(id)).await
}

pub async fn update_template(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
    Json(body): Json<ReportTemplate>,
) -> Json<ApiResponse<ReportTemplate>> {
    let rows = {
        let conn = pool.lock().unwrap();
        let ds_json = body.data_sources.to_string();
        conn.execute(
            "UPDATE report_templates SET name=?1, description=?2, template_html=?3, data_sources=?4,
             schedule_cron=?5 WHERE id=?6",
            rusqlite::params![
                body.name,
                body.description,
                body.template_html,
                ds_json,
                body.schedule_cron,
                id,
            ],
        )
        .unwrap_or(0)
    };

    if rows == 0 {
        return Json(ApiResponse::err(404, "Report template not found"));
    }

    get_template(State(pool), Path(id)).await
}

pub async fn delete_template(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<String>> {
    let conn = pool.lock().unwrap();
    match conn.execute(
        "DELETE FROM report_templates WHERE id = ?1",
        rusqlite::params![id],
    ) {
        Ok(rows) if rows > 0 => Json(ApiResponse::success("Report template deleted".to_string())),
        Ok(_) => Json(ApiResponse::err(404, "Report template not found")),
        Err(e) => Json(ApiResponse::err(500, &format!("Delete failed: {}", e))),
    }
}

pub async fn generate_report(
    State(pool): State<DbPool>,
    Json(body): Json<GenerateReportRequest>,
) -> Json<ApiResponse<GeneratedReport>> {
    let conn = pool.lock().unwrap();
    let template_result = conn.query_row(
        "SELECT id, name, description, template_html, data_sources, schedule_cron, created_at
         FROM report_templates WHERE id = ?1",
        rusqlite::params![body.template_id],
        |row| {
            Ok(ReportTemplate {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                description: row.get(2)?,
                template_html: row.get(3)?,
                data_sources: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                schedule_cron: row.get(5)?,
                created_at: row.get(6)?,
            })
        },
    );
    drop(conn);

    match template_result {
        Ok(template) => {
            let engine = ReportEngine::new();
            match engine.generate_report(&pool, &template, body.parameters.as_ref()) {
                Ok(report) => Json(ApiResponse::success(report)),
                Err(e) => Json(ApiResponse::err(500, &format!("Report generation failed: {}", e))),
            }
        }
        Err(_) => Json(ApiResponse::err(404, "Report template not found")),
    }
}

pub async fn report_history(
    State(pool): State<DbPool>,
) -> Json<ApiResponse<Vec<serde_json::Value>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, tool_type, target, result, executed_at
             FROM diag_tools_log WHERE tool_type = 'report' ORDER BY id DESC LIMIT 20",
        )
        .unwrap();

    let history: Vec<serde_json::Value> = stmt
        .query_map([], |row| {
            let result_str: String = row.get(3)?;
            let result_json: serde_json::Value =
                serde_json::from_str(&result_str).unwrap_or_default();
            Ok(serde_json::json!({
                "id": row.get::<_, i64>(0)?,
                "tool_type": row.get::<_, String>(1)?,
                "target": row.get::<_, String>(2)?,
                "result": result_json,
                "executed_at": row.get::<_, String>(4)?
            }))
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(history))
}
