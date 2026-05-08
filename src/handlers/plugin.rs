use axum::{extract::State, Json};
use crate::server::AppState;
use crate::models::api::*;
use crate::models::plugin::*;

pub async fn register_plugin(
    State(state): State<AppState>,
    Json(req): Json<PluginRegisterRequest>,
) -> Json<ApiResponse<Plugin>> {
    match state.plugin_registry.register(req).await {
        Ok(plugin) => Json(ApiResponse::ok(plugin)),
        Err(e) => Json(ApiResponse::err(CODE_INTERNAL, e)),
    }
}

pub async fn list_plugins(
    State(state): State<AppState>,
) -> Json<ApiResponse<PluginList>> {
    let list = state.plugin_registry.list().await;
    Json(ApiResponse::ok(list))
}

pub async fn get_plugin(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Json<ApiResponse<Plugin>> {
    match state.plugin_registry.get(&id).await {
        Ok(plugin) => Json(ApiResponse::ok(plugin)),
        Err(e) => Json(ApiResponse::err(CODE_NOT_FOUND, e)),
    }
}

pub async fn update_plugin(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
    Json(req): Json<PluginUpdateRequest>,
) -> Json<ApiResponse<Plugin>> {
    match state.plugin_registry.update(&id, req).await {
        Ok(plugin) => Json(ApiResponse::ok(plugin)),
        Err(e) => Json(ApiResponse::err(CODE_NOT_FOUND, e)),
    }
}

pub async fn delete_plugin(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Json<ApiResponse<String>> {
    match state.plugin_registry.delete(&id).await {
        Ok(true) => Json(ApiResponse::ok(format!("Plugin {} deleted", id))),
        Ok(false) => Json(ApiResponse::err(CODE_NOT_FOUND, format!("Plugin {} not found", id))),
        Err(e) => Json(ApiResponse::err(CODE_INTERNAL, e)),
    }
}

pub async fn execute_plugin(
    State(state): State<AppState>,
    Json(req): Json<PluginExecuteRequest>,
) -> Json<ApiResponse<PluginExecuteResult>> {
    let result = state.plugin_registry.execute(req).await;
    Json(ApiResponse::ok(result))
}
