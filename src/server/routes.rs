use axum::{Router, routing::{get, post, put, delete}};
use crate::server::AppState;
use crate::handlers::*;

pub fn create_routes() -> Router<AppState> {
    let api_v1 = Router::new()
        // Health
        .route("/health", get(health::health_check))
        .route("/health/ready", get(health::readiness_check))
        // Plugin Registry
        .route("/plugins", get(plugin::list_plugins))
        .route("/plugins", post(plugin::register_plugin))
        .route("/plugins/:id", get(plugin::get_plugin))
        .route("/plugins/:id", put(plugin::update_plugin))
        .route("/plugins/:id", delete(plugin::delete_plugin))
        .route("/plugins/execute", post(plugin::execute_plugin))
        // WASM Engine
        .route("/wasm", get(wasm::list_wasm_modules))
        .route("/wasm/upload", post(wasm::upload_wasm))
        .route("/wasm/:id", get(wasm::get_wasm_module))
        .route("/wasm/:id", delete(wasm::delete_wasm))
        .route("/wasm/execute", post(wasm::execute_wasm))
        // Pipeline Engine
        .route("/pipelines", get(pipeline::list_pipelines))
        .route("/pipelines", post(pipeline::create_pipeline))
        .route("/pipelines/:id", get(pipeline::get_pipeline))
        .route("/pipelines/:id", delete(pipeline::delete_pipeline))
        .route("/pipelines/:id/execute", post(pipeline::execute_pipeline))
        .route("/pipelines/executions", get(pipeline::list_pipeline_executions))
        // Notification Manager
        .route("/notifications/send", post(notification::send_notification))
        .route("/notifications/history", get(notification::get_notification_history))
        .route("/notifications/channels", get(notification::get_channels))
        // Auth Engine
        .route("/auth/login", post(auth::login))
        .route("/auth/verify/:token", get(auth::verify_token))
        .route("/auth/roles", get(auth::get_roles))
        .route("/auth/roles", post(auth::create_role))
        .route("/auth/permissions/:user_id/:permission", get(auth::check_permission))
        // User Management
        .route("/users", get(user::list_users))
        .route("/users", post(user::create_user))
        .route("/users/:id", get(user::get_user))
        .route("/users/:id", put(user::update_user))
        .route("/users/:id", delete(user::delete_user))
        .route("/users/:id/password", put(user::change_password))
        // Dashboard
        .route("/dashboard/summary", get(dashboard::get_dashboard_summary))
        .route("/dashboard/metrics", get(dashboard::get_dashboard_metrics))
        .route("/dashboard/activity", get(dashboard::get_recent_activity))
        .route("/dashboard/layout", get(dashboard::get_dashboard_layout))
        // Audit
        .route("/audit/log", post(audit::log_event))
        .route("/audit/logs", get(audit::query_audit_logs))
        .route("/audit/summary", get(audit::get_audit_summary));

    Router::new()
        .route("/", get(serve_index))
        .nest("/api/v1", api_v1)
}

async fn serve_index() -> axum::response::Html<&'static str> {
    axum::response::Html(include_str!("../../static/index.html"))
}
