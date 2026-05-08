use axum::{Router, routing::{get, post, delete}};
use crate::server::AppState;
use crate::handlers::*;

pub fn create_routes() -> Router<AppState> {
    let api_v1 = Router::new()
        // Health
        .route("/health", get(health::health_check))
        .route("/health/ready", get(health::readiness_check))
        // AI / LLM
        .route("/ai/chat", post(ai::llm_chat))
        .route("/ai/diagnose", post(ai::run_diagnosis))
        .route("/ai/diagnosis/:diagnosis_id", get(ai::get_diagnosis))
        .route("/ai/tools", get(ai::get_tools))
        .route("/ai/tools/execute", post(ai::execute_tool))
        // Knowledge Base / RAG
        .route("/knowledge/ingest", post(knowledge::ingest_knowledge))
        .route("/knowledge/query", post(knowledge::rag_query))
        .route("/knowledge/search", get(knowledge::search_knowledge))
        .route("/knowledge/stats", get(knowledge::get_knowledge_stats))
        .route("/knowledge/:id", delete(knowledge::delete_knowledge))
        // Forecast
        .route("/forecast", post(forecast::create_forecast))
        .route("/metrics", post(forecast::ingest_metric))
        .route("/metrics/:metric_name", get(forecast::get_metric_history))
        // Alert Correlation
        .route("/alerts/ingest", post(forecast::ingest_alert))
        .route("/alerts/correlate", post(forecast::correlate_alerts))
        .route("/alerts", get(forecast::get_alerts))
        // Config Generator
        .route("/config/generate", post(forecast::generate_config))
        .route("/config/templates", get(forecast::get_config_templates))
        // Remediation
        .route("/remediation/plan", post(forecast::generate_remediation_plan))
        .route("/remediation/execute", post(forecast::execute_remediation))
        .route("/remediation/history", get(forecast::get_remediation_history));

    Router::new()
        .route("/", get(serve_index))
        .nest("/api/v1", api_v1)
}

async fn serve_index() -> axum::response::Html<&'static str> {
    axum::response::Html(include_str!("../../static/index.html"))
}
