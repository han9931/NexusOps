use axum::{
    extract::{Path, State},
    Json,
};
use crate::db::DbPool;
use crate::models::api::ApiResponse;
use crate::models::workflow::{WorkflowDefinition, WorkflowNodeRun, WorkflowRun};
use crate::services::workflow_engine::WorkflowEngine;
use serde_json::json;

pub async fn list_definitions(
    State(pool): State<DbPool>,
) -> Json<ApiResponse<Vec<WorkflowDefinition>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, name, description, nodes, version, created_at, updated_at
             FROM workflow_definitions ORDER BY id DESC",
        )
        .unwrap();

    let definitions: Vec<WorkflowDefinition> = stmt
        .query_map([], |row| {
            let nodes_json: String = row.get(3)?;
            Ok(WorkflowDefinition {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                description: row.get(2)?,
                nodes: serde_json::from_str(&nodes_json).unwrap_or_default(),
                version: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(definitions))
}

pub async fn get_definition(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<WorkflowDefinition>> {
    let conn = pool.lock().unwrap();
    let result = conn.query_row(
        "SELECT id, name, description, nodes, version, created_at, updated_at
         FROM workflow_definitions WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            let nodes_json: String = row.get(3)?;
            Ok(WorkflowDefinition {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                description: row.get(2)?,
                nodes: serde_json::from_str(&nodes_json).unwrap_or_default(),
                version: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        },
    );

    match result {
        Ok(d) => Json(ApiResponse::success(d)),
        Err(_) => Json(ApiResponse::err(404, "Workflow definition not found")),
    }
}

pub async fn create_definition(
    State(pool): State<DbPool>,
    Json(body): Json<WorkflowDefinition>,
) -> Json<ApiResponse<WorkflowDefinition>> {
    let nodes_json = serde_json::to_string(&body.nodes).unwrap_or_else(|_| "[]".to_string());
    let id = {
        let conn = pool.lock().unwrap();
        let result = conn.execute(
            "INSERT INTO workflow_definitions (name, description, nodes, version)
             VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![body.name, body.description, nodes_json, body.version],
        );

        match result {
            Ok(_) => conn.last_insert_rowid(),
            Err(e) => {
                return Json(ApiResponse::err(500, &format!("Create failed: {}", e)));
            }
        }
    };

    get_definition(State(pool), Path(id)).await
}

pub async fn update_definition(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
    Json(body): Json<WorkflowDefinition>,
) -> Json<ApiResponse<WorkflowDefinition>> {
    let nodes_json = serde_json::to_string(&body.nodes).unwrap_or_else(|_| "[]".to_string());
    let rows = {
        let conn = pool.lock().unwrap();
        conn.execute(
            "UPDATE workflow_definitions SET name=?1, description=?2, nodes=?3, version=?4,
             updated_at=datetime('now') WHERE id=?5",
            rusqlite::params![body.name, body.description, nodes_json, body.version, id],
        )
        .unwrap_or(0)
    };

    if rows == 0 {
        return Json(ApiResponse::err(404, "Workflow definition not found"));
    }

    get_definition(State(pool), Path(id)).await
}

pub async fn delete_definition(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<String>> {
    let conn = pool.lock().unwrap();
    match conn.execute(
        "DELETE FROM workflow_definitions WHERE id = ?1",
        rusqlite::params![id],
    ) {
        Ok(rows) if rows > 0 => {
            Json(ApiResponse::success("Workflow definition deleted".to_string()))
        }
        Ok(_) => Json(ApiResponse::err(404, "Workflow definition not found")),
        Err(e) => Json(ApiResponse::err(500, &format!("Delete failed: {}", e))),
    }
}

pub async fn run_workflow(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<serde_json::Value>> {
    let conn = pool.lock().unwrap();
    let result = conn.query_row(
        "SELECT id, name, description, nodes, version, created_at, updated_at
         FROM workflow_definitions WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            let nodes_json: String = row.get(3)?;
            Ok(WorkflowDefinition {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                description: row.get(2)?,
                nodes: serde_json::from_str(&nodes_json).unwrap_or_default(),
                version: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        },
    );
    drop(conn);

    match result {
        Ok(def) => {
            let engine = WorkflowEngine::new();
            match engine.execute_workflow(&pool, &def, "api") {
                Ok(run_id) => Json(ApiResponse::success(json!({
                    "definition_id": id,
                    "run_id": run_id,
                    "status": "completed"
                }))),
                Err(e) => Json(ApiResponse::err(500, &format!("Workflow execution failed: {}", e))),
            }
        }
        Err(_) => Json(ApiResponse::err(404, "Workflow definition not found")),
    }
}

pub async fn list_runs(
    State(pool): State<DbPool>,
) -> Json<ApiResponse<Vec<WorkflowRun>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, definition_id, status, started_at, completed_at, triggered_by, created_at
             FROM workflow_runs ORDER BY id DESC LIMIT 50",
        )
        .unwrap();

    let runs: Vec<WorkflowRun> = stmt
        .query_map([], |row| {
            Ok(WorkflowRun {
                id: Some(row.get(0)?),
                definition_id: row.get(1)?,
                status: row.get(2)?,
                started_at: row.get(3)?,
                completed_at: row.get(4)?,
                triggered_by: row.get(5)?,
                created_at: row.get(6)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(runs))
}

pub async fn get_run(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<WorkflowRun>> {
    let conn = pool.lock().unwrap();
    let result = conn.query_row(
        "SELECT id, definition_id, status, started_at, completed_at, triggered_by, created_at
         FROM workflow_runs WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(WorkflowRun {
                id: Some(row.get(0)?),
                definition_id: row.get(1)?,
                status: row.get(2)?,
                started_at: row.get(3)?,
                completed_at: row.get(4)?,
                triggered_by: row.get(5)?,
                created_at: row.get(6)?,
            })
        },
    );

    match result {
        Ok(r) => Json(ApiResponse::success(r)),
        Err(_) => Json(ApiResponse::err(404, "Workflow run not found")),
    }
}

pub async fn get_run_nodes(
    State(pool): State<DbPool>,
    Path(run_id): Path<i64>,
) -> Json<ApiResponse<Vec<WorkflowNodeRun>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, run_id, node_id, node_name, status, started_at, completed_at,
                    output, error_message, retry_count
             FROM workflow_node_runs WHERE run_id = ?1",
        )
        .unwrap();

    let nodes: Vec<WorkflowNodeRun> = stmt
        .query_map(rusqlite::params![run_id], |row| {
            Ok(WorkflowNodeRun {
                id: Some(row.get(0)?),
                run_id: row.get(1)?,
                node_id: row.get(2)?,
                node_name: row.get(3)?,
                status: row.get(4)?,
                started_at: row.get(5)?,
                completed_at: row.get(6)?,
                output: row.get(7)?,
                error_message: row.get(8)?,
                retry_count: row.get(9)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(nodes))
}
