use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct RemediationRequest {
    pub alert_id: Option<String>,
    pub diagnosis_id: Option<String>,
    pub incident_description: String,
    pub affected_devices: Option<Vec<String>>,
    pub auto_approve: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct RemediationPlan {
    pub plan_id: String,
    pub title: String,
    pub description: String,
    pub steps: Vec<RemediationStep>,
    pub estimated_duration_seconds: u64,
    pub risk_level: String,
    pub requires_approval: bool,
}

#[derive(Debug, Serialize, Clone)]
pub struct RemediationStep {
    pub step_number: usize,
    pub action: String,
    pub target: String,
    pub command: Option<String>,
    pub rollback_command: Option<String>,
    pub expected_outcome: String,
    pub timeout_seconds: u64,
}

#[derive(Debug, Serialize)]
pub struct RemediationResult {
    pub plan_id: String,
    pub status: String,
    pub steps_executed: Vec<StepExecutionResult>,
    pub overall_success: bool,
    pub duration_ms: u64,
}

#[derive(Debug, Serialize)]
pub struct StepExecutionResult {
    pub step_number: usize,
    pub action: String,
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Serialize)]
pub struct RemediationHistory {
    pub plans: Vec<RemediationPlanSummary>,
}

#[derive(Debug, Serialize)]
pub struct RemediationPlanSummary {
    pub plan_id: String,
    pub title: String,
    pub status: String,
    pub created_at: String,
    pub executed_at: Option<String>,
}
