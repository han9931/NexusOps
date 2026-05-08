use axum::{extract::State, Json};
use crate::server::AppState;
use crate::models::api::*;
use crate::models::user::*;

pub async fn create_user(
    State(state): State<AppState>,
    Json(req): Json<UserCreateRequest>,
) -> Json<ApiResponse<User>> {
    match state.auth_engine.create_user(req).await {
        Ok(user) => Json(ApiResponse::ok(user)),
        Err(e) => Json(ApiResponse::err(CODE_VALIDATION, e)),
    }
}

pub async fn list_users(
    State(state): State<AppState>,
) -> Json<ApiResponse<UserList>> {
    let list = state.auth_engine.list_users().await;
    Json(ApiResponse::ok(list))
}

pub async fn get_user(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Json<ApiResponse<User>> {
    match state.auth_engine.get_user(&id).await {
        Ok(user) => Json(ApiResponse::ok(user)),
        Err(e) => Json(ApiResponse::err(CODE_NOT_FOUND, e)),
    }
}

pub async fn update_user(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
    Json(req): Json<UserUpdateRequest>,
) -> Json<ApiResponse<User>> {
    match state.auth_engine.update_user(&id, req).await {
        Ok(user) => Json(ApiResponse::ok(user)),
        Err(e) => Json(ApiResponse::err(CODE_NOT_FOUND, e)),
    }
}

pub async fn delete_user(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Json<ApiResponse<String>> {
    match state.auth_engine.delete_user(&id).await {
        Ok(true) => Json(ApiResponse::ok(format!("User {} deleted", id))),
        Ok(false) => Json(ApiResponse::err(CODE_NOT_FOUND, format!("User {} not found", id))),
        Err(e) => Json(ApiResponse::err(CODE_INTERNAL, e)),
    }
}

pub async fn change_password(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
    Json(req): Json<PasswordChangeRequest>,
) -> Json<ApiResponse<String>> {
    match state.auth_engine.change_password(&id, &req.current_password, &req.new_password).await {
        Ok(()) => Json(ApiResponse::ok("Password changed successfully".into())),
        Err(e) => Json(ApiResponse::err(CODE_UNAUTHORIZED, e)),
    }
}
