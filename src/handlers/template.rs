use axum::{
    extract::{Path, State},
    Json,
};
use crate::db::DbPool;
use crate::models::api::ApiResponse;
use crate::models::template::{ConfigTemplate, RenderRequest, RenderResult};
use crate::services::template_engine::TemplateEngine;

pub async fn list_templates(
    State(pool): State<DbPool>,
) -> Json<ApiResponse<Vec<ConfigTemplate>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, name, description, template_content, variables, category, version, created_at, updated_at
             FROM config_templates ORDER BY id DESC",
        )
        .unwrap();

    let templates: Vec<ConfigTemplate> = stmt
        .query_map([], |row| {
            Ok(ConfigTemplate {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                description: row.get(2)?,
                template_content: row.get(3)?,
                variables: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                category: row.get(5)?,
                version: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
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
) -> Json<ApiResponse<ConfigTemplate>> {
    let conn = pool.lock().unwrap();
    let result = conn.query_row(
        "SELECT id, name, description, template_content, variables, category, version, created_at, updated_at
         FROM config_templates WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(ConfigTemplate {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                description: row.get(2)?,
                template_content: row.get(3)?,
                variables: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                category: row.get(5)?,
                version: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        },
    );

    match result {
        Ok(t) => Json(ApiResponse::success(t)),
        Err(_) => Json(ApiResponse::err(404, "Template not found")),
    }
}

pub async fn create_template(
    State(pool): State<DbPool>,
    Json(body): Json<ConfigTemplate>,
) -> Json<ApiResponse<ConfigTemplate>> {
    let id = {
        let conn = pool.lock().unwrap();
        let vars_json = body.variables.to_string();
        let result = conn.execute(
            "INSERT INTO config_templates (name, description, template_content, variables, category, version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                body.name,
                body.description,
                body.template_content,
                vars_json,
                body.category,
                body.version,
            ],
        );

        match result {
            Ok(_) => conn.last_insert_rowid(),
            Err(e) => {
                return Json(ApiResponse::err(500, &format!("Failed to create template: {}", e)));
            }
        }
    };

    get_template(State(pool), Path(id)).await
}

pub async fn update_template(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
    Json(body): Json<ConfigTemplate>,
) -> Json<ApiResponse<ConfigTemplate>> {
    let rows = {
        let conn = pool.lock().unwrap();
        let vars_json = body.variables.to_string();
        conn.execute(
            "UPDATE config_templates SET name=?1, description=?2, template_content=?3, variables=?4,
             category=?5, version=?6, updated_at=datetime('now') WHERE id=?7",
            rusqlite::params![
                body.name,
                body.description,
                body.template_content,
                vars_json,
                body.category,
                body.version,
                id,
            ],
        )
        .unwrap_or(0)
    };

    if rows == 0 {
        return Json(ApiResponse::err(404, "Template not found"));
    }

    get_template(State(pool), Path(id)).await
}

pub async fn delete_template(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<String>> {
    let conn = pool.lock().unwrap();
    match conn.execute("DELETE FROM config_templates WHERE id = ?1", rusqlite::params![id]) {
        Ok(rows) if rows > 0 => Json(ApiResponse::success("Template deleted".to_string())),
        Ok(_) => Json(ApiResponse::err(404, "Template not found")),
        Err(e) => Json(ApiResponse::err(500, &format!("Delete failed: {}", e))),
    }
}

pub async fn render_template(
    State(pool): State<DbPool>,
    Json(body): Json<RenderRequest>,
) -> Json<ApiResponse<RenderResult>> {
    let conn = pool.lock().unwrap();
    let template: Result<ConfigTemplate, _> = conn.query_row(
        "SELECT id, name, description, template_content, variables, category, version, created_at, updated_at
         FROM config_templates WHERE id = ?1",
        rusqlite::params![body.template_id],
        |row| {
            Ok(ConfigTemplate {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                description: row.get(2)?,
                template_content: row.get(3)?,
                variables: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                category: row.get(5)?,
                version: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        },
    );
    drop(conn);

    match template {
        Ok(t) => {
            let engine = TemplateEngine::new();
            match engine.render(&t.template_content, &body.variables) {
                Ok(rendered) => Json(ApiResponse::success(RenderResult {
                    rendered,
                    template_name: t.name,
                })),
                Err(e) => Json(ApiResponse::err(400, &format!("Render error: {}", e))),
            }
        }
        Err(_) => Json(ApiResponse::err(404, "Template not found")),
    }
}

pub async fn preview_template() -> Json<ApiResponse<RenderResult>> {
    Json(ApiResponse::err(
        400,
        "Use POST /api/templates/render with a template_id",
    ))
}
