use axum::{extract::State, Json};
use crate::server::AppState;
use crate::models::api::*;
use crate::models::pipeline::*;

pub async fn create_pipeline(
    State(state): State<AppState>,
    Json(req): Json<PipelineCreateRequest>,
) -> Json<ApiResponse<Pipeline>> {
    match state.pipeline_engine.create(req).await {
        Ok(pipeline) => Json(ApiResponse::ok(pipeline)),
        Err(e) => Json(ApiResponse::err(CODE_INTERNAL, e)),
    }
}

pub async fn list_pipelines(
    State(state): State<AppState>,
) -> Json<ApiResponse<Vec<Pipeline>>> {
    let pipelines = state.pipeline_engine.list().await;
    Json(ApiResponse::ok(pipelines))
}

pub async fn get_pipeline(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Json<ApiResponse<Pipeline>> {
    match state.pipeline_engine.get(&id).await {
        Ok(pipeline) => Json(ApiResponse::ok(pipeline)),
        Err(e) => Json(ApiResponse::err(CODE_NOT_FOUND, e)),
    }
}

pub async fn delete_pipeline(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Json<ApiResponse<String>> {
    match state.pipeline_engine.delete(&id).await {
        Ok(true) => Json(ApiResponse::ok(format!("Pipeline {} deleted", id))),
        Ok(false) => Json(ApiResponse::err(CODE_NOT_FOUND, format!("Pipeline {} not found", id))),
        Err(e) => Json(ApiResponse::err(CODE_INTERNAL, e)),
    }
}

pub async fn execute_pipeline(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Json<ApiResponse<PipelineExecution>> {
    match state.pipeline_engine.execute(&id).await {
        Ok(execution) => Json(ApiResponse::ok(execution)),
        Err(e) => Json(ApiResponse::err(CODE_INTERNAL, e)),
    }
}

pub async fn list_pipeline_executions(
    State(state): State<AppState>,
) -> Json<ApiResponse<PipelineExecutionList>> {
    let list = state.pipeline_engine.get_executions().await;
    Json(ApiResponse::ok(list))
}
