mod db;
mod handlers;
mod models;
mod routes;
mod server;
mod services;

use tracing::info;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "nexus_ops_stage3=info,tower_http=info".into()),
        )
        .init();

    info!("Starting NexusOps Stage 3 v0.3.0");

    // Initialize database
    let pool = db::init_db("nexus_ops_stage3.db");
    db::run_migration(&pool);

    // Clone pool for background tasks
    let scheduler_pool = pool.clone();
    let bgp_pool = pool.clone();

    // Start background scheduler
    tokio::spawn(async move {
        services::scheduler::start_scheduler(scheduler_pool).await;
    });

    // Start BGP collector (5-minute interval)
    tokio::spawn(async move {
        services::bgp_collector::start_bgp_collector(bgp_pool).await;
    });

    // Build application router
    let app = routes::create_app(pool);

    // Start Axum server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("Failed to bind to port 8080");

    info!("Server listening on http://0.0.0.0:8080");

    axum::serve(listener, app)
        .await
        .expect("Server error");
}
