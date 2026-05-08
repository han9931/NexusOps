use axum::{extract::State, Json};
use crate::server::AppState;
use crate::models::api::*;
use crate::models::user::*;

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Json<ApiResponse<LoginResponse>> {
    match state.auth_engine.login(req).await {
        Ok(response) => Json(ApiResponse::ok(response)),
        Err(e) => Json(ApiResponse::err(CODE_UNAUTHORIZED, e)),
    }
}

pub async fn verify_token(
    State(state): State<AppState>,
    axum::extract::Path(token): axum::extract::Path<String>,
) -> Json<ApiResponse<User>> {
    match state.auth_engine.verify_token(&token).await {
        Ok(user) => Json(ApiResponse::ok(user)),
        Err(e) => Json(ApiResponse::err(CODE_UNAUTHORIZED, e)),
    }
}

pub async fn get_roles(
    State(state): State<AppState>,
) -> Json<ApiResponse<RoleList>> {
    let roles = state.auth_engine.get_roles().await;
    Json(ApiResponse::ok(roles))
}

pub async fn create_role(
    State(state): State<AppState>,
    Json(req): Json<RoleCreateRequest>,
) -> Json<ApiResponse<Role>> {
    match state.auth_engine.create_role(req).await {
        Ok(role) => Json(ApiResponse::ok(role)),
        Err(e) => Json(ApiResponse::err(CODE_INTERNAL, e)),
    }
}

pub async fn check_permission(
    State(state): State<AppState>,
    axum::extract::Path((user_id, permission)): axum::extract::Path<(String, String)>,
) -> Json<ApiResponse<serde_json::Value>> {
    let has_perm = state.auth_engine.has_permission(&user_id, &permission).await;
    Json(ApiResponse::ok(serde_json::json!({
        "user_id": user_id,
        "permission": permission,
        "granted": has_perm,
    })))
}
