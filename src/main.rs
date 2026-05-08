mod database;
mod handlers;
mod models;
mod server;
mod services;

use crate::database::Database;
use crate::server::AppState;
use crate::services::snmp::SnmpClient;
use crate::services::ssh_pool::SshPool;
use crate::services::syslog_server::SyslogServer;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "nexus_ops_stage2=info,tower_http=info".into()),
        )
        .init();

    tracing::info!("NexusOps Stage 2 starting...");

    // Initialize database
    let db = Database::new("nexus_ops_stage2.db").expect("Failed to initialize database");
    db.run_migration().expect("Failed to run database migration");
    tracing::info!("Database initialized");

    // Create services
    let db_pool = db.pool();
    let snmp_client = SnmpClient::new(db_pool.clone());
    let ssh_pool = SshPool::new(20);

    // Build app state
    let app_state = AppState::new(db, snmp_client, ssh_pool);

    // Start syslog UDP server in background on port 1514
    let syslog_server = SyslogServer::new(app_state.db.pool(), "0.0.0.0:1514");
    tokio::spawn(async move {
        if let Err(e) = syslog_server.start().await {
            tracing::error!("Syslog server error: {}", e);
        }
    });
    tracing::info!("Syslog server started on 0.0.0.0:1514");

    // Start alert engine evaluation loop (every 60s)
    let alert_engine_arc = app_state.alert_engine.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
            // evaluate_all is sync; drop the MutexGuard before any await
            let result = {
                let mut engine = alert_engine_arc.lock().expect("AlertEngine lock poisoned");
                engine.evaluate_all()
            };
            match result {
                Ok(alerts) => {
                    if !alerts.is_empty() {
                        tracing::info!("Alert engine: {} new alerts triggered", alerts.len());
                    }
                }
                Err(e) => tracing::error!("Alert engine evaluation error: {}", e),
            }
        }
    });
    tracing::info!("Alert engine loop started (interval: 60s)");

    // Start resource collector loop (every 300s)
    let collector_arc = app_state.collector.clone();
    tokio::spawn(async move {
        // Wait 30s before first collection to let everything settle
        tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
        loop {
            match collector_arc.collect_all().await {
                Ok(snapshots) => {
                    tracing::info!("Resource collector: {} snapshots collected", snapshots.len());
                }
                Err(e) => tracing::error!("Resource collector error: {}", e),
            }
            tokio::time::sleep(tokio::time::Duration::from_secs(300)).await;
        }
    });
    tracing::info!("Resource collector started (interval: 300s)");

    // Build routes
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = crate::server::routes::create_routes()
        .layer(cors)
        .nest_service("/", ServeDir::new("static"))
        .with_state(app_state);

    // Start HTTP server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("Failed to bind to port 8080");

    tracing::info!("HTTP server listening on http://0.0.0.0:8080");

    axum::serve(listener, app)
        .await
        .expect("Server error");
}
