use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct LlmRequest {
    pub prompt: String,
    pub model: Option<String>,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f32>,
}

#[derive(Debug, Serialize)]
pub struct LlmResponse {
    pub text: String,
    pub model_used: String,
    pub tokens_used: u32,
    pub latency_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReActStep {
    pub step_id: usize,
    pub thought: String,
    pub action: String,
    pub observation: String,
}

#[derive(Debug, Deserialize)]
pub struct DiagnosisRequest {
    pub alert_id: Option<String>,
    pub incident_description: String,
    pub context_data: Option<serde_json::Value>,
    pub max_steps: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct DiagnosisResult {
    pub diagnosis_id: String,
    pub root_cause: String,
    pub confidence: f32,
    pub steps: Vec<ReActStep>,
    pub recommendations: Vec<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Serialize)]
pub struct LlmModelInfo {
    pub name: String,
    pub provider: String,
    pub max_tokens: u32,
    pub available: bool,
}
