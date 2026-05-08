use axum::Router;
use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;

use super::AppState;
use crate::handlers;

pub fn build_router(conn: Connection) -> Router {
    let state = AppState {
        db: Arc::new(Mutex::new(conn)),
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        // API routes
        .nest(
            "/api",
            Router::new()
                .route("/health", axum::routing::get(handlers::health::health_check))
                .route("/devices", axum::routing::get(handlers::device::list_devices))
                .route("/devices", axum::routing::post(handlers::device::create_device))
                .route("/devices/{id}", axum::routing::get(handlers::device::get_device))
                .route("/devices/{id}", axum::routing::put(handlers::device::update_device))
                .route("/devices/{id}", axum::routing::delete(handlers::device::delete_device)),
        )
        // Static file serving
        .nest_service("/", ServeDir::new("static"))
        .layer(cors)
        .with_state(state)
}
