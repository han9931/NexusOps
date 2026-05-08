use axum::{extract::State, Json};
use crate::server::AppState;
use crate::models::{ApiResponse, CODE_NOT_FOUND, CODE_INTERNAL};
use crate::models::ai::*;
use crate::models::ops_tools::*;

pub async fn llm_chat(
    State(state): State<AppState>,
    Json(req): Json<LlmRequest>,
) -> Json<ApiResponse<LlmResponse>> {
    let response = state.llm_router.route(req).await;
    Json(ApiResponse::ok(response))
}

pub async fn run_diagnosis(
    State(state): State<AppState>,
    Json(req): Json<DiagnosisRequest>,
) -> Json<ApiResponse<DiagnosisResult>> {
    let result = state.llm_router.diagnose(req).await;
    // Store in DB
    state.diagnosis_engine.store_diagnosis(&result.diagnosis_id, &result.root_cause, result.confidence).await;
    Json(ApiResponse::ok(result))
}

pub async fn get_diagnosis(
    State(state): State<AppState>,
    axum::extract::Path(diagnosis_id): axum::extract::Path<String>,
) -> Json<ApiResponse<DiagnosisResult>> {
    Json(ApiResponse::err(CODE_NOT_FOUND, format!("Diagnosis {} not found in persistent store. Use POST /api/v1/ai/diagnose to create one.", diagnosis_id)))
}

pub async fn get_tools(
    State(_state): State<AppState>,
) -> Json<ApiResponse<AvailableTools>> {
    let tools = vec![
        OpsTool {
            name: "collect_metrics".into(),
            description: "Collect system metrics from target devices".into(),
            tool_type: "diagnostic".into(),
            parameters_schema: serde_json::json!({"device_id": "string", "metrics": ["cpu", "memory", "disk"]}),
        },
        OpsTool {
            name: "query_logs".into(),
            description: "Query system and application logs".into(),
            tool_type: "diagnostic".into(),
            parameters_schema: serde_json::json!({"time_range": "string", "filter": "string"}),
        },
        OpsTool {
            name: "check_dependencies".into(),
            description: "Check service dependencies health".into(),
            tool_type: "diagnostic".into(),
            parameters_schema: serde_json::json!({"service_name": "string"}),
        },
        OpsTool {
            name: "restart_service".into(),
            description: "Restart a system service".into(),
            tool_type: "remediation".into(),
            parameters_schema: serde_json::json!({"service_name": "string", "graceful": "boolean"}),
        },
    ];

    Json(ApiResponse::ok(AvailableTools { tools }))
}

pub async fn execute_tool(
    State(_state): State<AppState>,
    Json(req): Json<ToolExecuteRequest>,
) -> Json<ApiResponse<ToolExecuteResult>> {
    let start = std::time::Instant::now();
    let output = serde_json::json!({
        "status": "simulated",
        "tool": req.tool_name,
        "params": req.parameters,
        "message": format!("Tool '{}' execution simulated successfully", req.tool_name),
    });

    Json(ApiResponse::ok(ToolExecuteResult {
        tool_name: req.tool_name,
        success: true,
        output,
        error: None,
        duration_ms: start.elapsed().as_millis() as u64,
    }))
}
