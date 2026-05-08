mod database;
mod handlers;
mod models;
mod server;

use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();

    tracing::info!("NexusOps Stage 1 starting...");

    // Initialize database
    let conn = database::init().expect("Failed to initialize database");
    tracing::info!("Database initialized");

    // Build and run server
    let app = server::routes::build_router(conn);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001")
        .await
        .expect("Failed to bind port 3001");

    tracing::info!("Server listening on http://0.0.0.0:3001");
    axum::serve(listener, app).await.unwrap();
}
