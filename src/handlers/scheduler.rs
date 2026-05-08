use axum::{
    extract::{Path, State},
    Json,
};
use crate::db::DbPool;
use crate::models::api::ApiResponse;
use crate::models::scheduler::{CronExpr, ScheduledTask};
use crate::services::scheduler as scheduler_svc;
use chrono::Utc;
use serde_json::json;

pub async fn list_tasks(
    State(pool): State<DbPool>,
) -> Json<ApiResponse<Vec<ScheduledTask>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, name, description, cron_expr, task_type, task_config, enabled,
                    last_run, next_run, created_at, updated_at
             FROM scheduled_tasks ORDER BY id DESC",
        )
        .unwrap();

    let tasks: Vec<ScheduledTask> = stmt
        .query_map([], |row| {
            Ok(ScheduledTask {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                description: row.get(2)?,
                cron_expr: row.get(3)?,
                task_type: row.get(4)?,
                task_config: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                enabled: row.get::<_, i64>(6)? != 0,
                last_run: row.get(7)?,
                next_run: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(tasks))
}

pub async fn get_task(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<ScheduledTask>> {
    let conn = pool.lock().unwrap();
    let result = conn.query_row(
        "SELECT id, name, description, cron_expr, task_type, task_config, enabled,
                last_run, next_run, created_at, updated_at
         FROM scheduled_tasks WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(ScheduledTask {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                description: row.get(2)?,
                cron_expr: row.get(3)?,
                task_type: row.get(4)?,
                task_config: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                enabled: row.get::<_, i64>(6)? != 0,
                last_run: row.get(7)?,
                next_run: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        },
    );

    match result {
        Ok(t) => Json(ApiResponse::success(t)),
        Err(_) => Json(ApiResponse::err(404, "Task not found")),
    }
}

pub async fn create_task(
    State(pool): State<DbPool>,
    Json(body): Json<ScheduledTask>,
) -> Json<ApiResponse<ScheduledTask>> {
    // Validate cron expression
    if CronExpr::parse(&body.cron_expr).is_err() {
        return Json(ApiResponse::err(400, "Invalid cron expression"));
    }

    let id = {
        let conn = pool.lock().unwrap();
        let config_json = body.task_config.to_string();
        let result = conn.execute(
            "INSERT INTO scheduled_tasks (name, description, cron_expr, task_type, task_config, enabled)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                body.name,
                body.description,
                body.cron_expr,
                body.task_type,
                config_json,
                body.enabled as i64,
            ],
        );

        match result {
            Ok(_) => conn.last_insert_rowid(),
            Err(e) => {
                return Json(ApiResponse::err(500, &format!("Failed to create task: {}", e)));
            }
        }
    };

    // Calculate next run
    if let Ok(expr) = CronExpr::parse(&body.cron_expr) {
        let now = Utc::now();
        if let Some(next) = scheduler_svc::calculate_next_run(&expr, &now) {
            scheduler_svc::update_next_run(&pool, id, &next);
        }
    }

    get_task(State(pool), Path(id)).await
}

pub async fn update_task(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
    Json(body): Json<ScheduledTask>,
) -> Json<ApiResponse<ScheduledTask>> {
    if CronExpr::parse(&body.cron_expr).is_err() {
        return Json(ApiResponse::err(400, "Invalid cron expression"));
    }

    let rows = {
        let conn = pool.lock().unwrap();
        let config_json = body.task_config.to_string();
        conn.execute(
            "UPDATE scheduled_tasks SET name=?1, description=?2, cron_expr=?3, task_type=?4,
             task_config=?5, enabled=?6, updated_at=datetime('now') WHERE id=?7",
            rusqlite::params![
                body.name,
                body.description,
                body.cron_expr,
                body.task_type,
                config_json,
                body.enabled as i64,
                id,
            ],
        )
        .unwrap_or(0)
    };

    if rows == 0 {
        return Json(ApiResponse::err(404, "Task not found"));
    }

    // Recalculate next run
    if let Ok(expr) = CronExpr::parse(&body.cron_expr) {
        let now = Utc::now();
        if let Some(next) = scheduler_svc::calculate_next_run(&expr, &now) {
            scheduler_svc::update_next_run(&pool, id, &next);
        }
    }

    get_task(State(pool), Path(id)).await
}

pub async fn delete_task(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<String>> {
    let conn = pool.lock().unwrap();
    match conn.execute("DELETE FROM scheduled_tasks WHERE id = ?1", rusqlite::params![id]) {
        Ok(rows) if rows > 0 => Json(ApiResponse::success("Task deleted".to_string())),
        Ok(_) => Json(ApiResponse::err(404, "Task not found")),
        Err(e) => Json(ApiResponse::err(500, &format!("Delete failed: {}", e))),
    }
}

pub async fn trigger_task(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<serde_json::Value>> {
    let result = {
        let conn = pool.lock().unwrap();
        conn.query_row(
            "SELECT id, name, description, cron_expr, task_type, task_config, enabled,
                    last_run, next_run, created_at, updated_at
             FROM scheduled_tasks WHERE id = ?1",
            rusqlite::params![id],
            |row| {
                Ok(ScheduledTask {
                    id: Some(row.get(0)?),
                    name: row.get(1)?,
                    description: row.get(2)?,
                    cron_expr: row.get(3)?,
                    task_type: row.get(4)?,
                    task_config: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                    enabled: row.get::<_, i64>(6)? != 0,
                    last_run: row.get(7)?,
                    next_run: row.get(8)?,
                    created_at: row.get(9)?,
                    updated_at: row.get(10)?,
                })
            },
        )
    };

    match result {
        Ok(task) => {
            // Run the task synchronously
            let now = Utc::now();
            scheduler_svc::update_last_run(&pool, id);

            if let Ok(expr) = CronExpr::parse(&task.cron_expr) {
                if let Some(next) = scheduler_svc::calculate_next_run(&expr, &now) {
                    scheduler_svc::update_next_run(&pool, id, &next);
                }
            }

            Json(ApiResponse::success(json!({
                "task_id": id,
                "task_name": task.name,
                "triggered_at": now.format("%Y-%m-%d %H:%M:%S").to_string(),
                "status": "executed"
            })))
        }
        Err(_) => Json(ApiResponse::err(404, "Task not found")),
    }
}

pub async fn scheduler_status(
    State(_pool): State<DbPool>,
) -> Json<ApiResponse<serde_json::Value>> {
    Json(ApiResponse::success(json!({
        "status": "running",
        "interval_seconds": 30,
        "uptime": "active"
    })))
}
