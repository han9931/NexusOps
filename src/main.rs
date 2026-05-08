mod database;
mod handlers;
mod models;
mod server;
mod services;

use database::Database;
use server::AppState;
use server::routes::create_routes;
use tower_http::cors::{CorsLayer, Any};
use tower_http::services::ServeDir;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("nexus_ops_stage4=info".parse().unwrap()))
        .init();

    tracing::info!("NexusOps Stage 4 v0.4.0 starting...");

    let db = Database::new("nexusops_stage4.db").expect("Failed to open database");
    db.run_migrations().expect("Failed to run migrations");

    let state = AppState::new(db);

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = create_routes()
        .layer(cors)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3004")
        .await
        .expect("Failed to bind to port 3004");

    tracing::info!("NexusOps Stage 4 listening on http://127.0.0.1:3004");

    axum::serve(listener, app).await.unwrap();
}
