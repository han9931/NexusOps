use axum::{extract::State, Json};
use crate::server::AppState;
use crate::models::api::*;
use crate::models::wasm_plugin::*;

pub async fn upload_wasm(
    State(state): State<AppState>,
    Json(req): Json<WasmPluginUploadRequest>,
) -> Json<ApiResponse<WasmPlugin>> {
    match state.wasm_engine.upload(req).await {
        Ok(plugin) => Json(ApiResponse::ok(plugin)),
        Err(e) => Json(ApiResponse::err(CODE_INTERNAL, e)),
    }
}

pub async fn list_wasm_modules(
    State(state): State<AppState>,
) -> Json<ApiResponse<WasmModuleList>> {
    let list = state.wasm_engine.list().await;
    Json(ApiResponse::ok(list))
}

pub async fn get_wasm_module(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Json<ApiResponse<WasmPlugin>> {
    match state.wasm_engine.get(&id).await {
        Ok(plugin) => Json(ApiResponse::ok(plugin)),
        Err(e) => Json(ApiResponse::err(CODE_NOT_FOUND, e)),
    }
}

pub async fn execute_wasm(
    State(state): State<AppState>,
    Json(req): Json<WasmExecuteRequest>,
) -> Json<ApiResponse<WasmExecuteResult>> {
    let result = state.wasm_engine.execute(req).await;
    Json(ApiResponse::ok(result))
}

pub async fn delete_wasm(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Json<ApiResponse<String>> {
    match state.wasm_engine.delete(&id).await {
        Ok(true) => Json(ApiResponse::ok(format!("WASM module {} deleted", id))),
        Ok(false) => Json(ApiResponse::err(CODE_NOT_FOUND, format!("WASM module {} not found", id))),
        Err(e) => Json(ApiResponse::err(CODE_INTERNAL, e)),
    }
}
