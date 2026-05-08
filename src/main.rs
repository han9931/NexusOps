mod database;
mod handlers;
mod models;
mod server;
mod services;

use database::Database;
use server::AppState;
use server::routes::create_routes;
use tower_http::cors::{CorsLayer, Any};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("nexus_ops_stage5=info".parse().unwrap()))
        .init();

    tracing::info!("NexusOps Stage 5 v0.5.0 starting...");

    let db = Database::new("nexusops_stage5.db").expect("Failed to open database");
    db.run_migrations().expect("Failed to run migrations");

    let state = AppState::new(db);

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = create_routes()
        .layer(cors)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3005")
        .await
        .expect("Failed to bind to port 3005");

    tracing::info!("NexusOps Stage 5 listening on http://127.0.0.1:3005");

    axum::serve(listener, app).await.unwrap();
}
