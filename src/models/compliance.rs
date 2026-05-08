use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceRule {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub category: String,
    pub rule_type: String,
    pub config_path: String,
    pub expected_value: String,
    pub severity: String,
    pub enabled: bool,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateComplianceRuleRequest {
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub rule_type: String,
    pub config_path: String,
    pub expected_value: String,
    pub severity: Option<String>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceResult {
    pub id: i64,
    pub rule_id: i64,
    pub device_id: i64,
    pub rule_name: String,
    pub device_name: String,
    pub status: String,
    pub actual_value: String,
    pub message: String,
    pub checked_at: String,
}

#[derive(Debug, Serialize)]
pub struct ComplianceSummary {
    pub total_checks: i64,
    pub pass: i64,
    pub fail: i64,
    pub error: i64,
    pub pass_rate_pct: f64,
}

#[derive(Debug, Deserialize)]
pub struct RunComplianceRequest {
    pub device_ids: Option<Vec<i64>>,
}
