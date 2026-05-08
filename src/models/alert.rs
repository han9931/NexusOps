use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertRule {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub metric_type: String,
    pub condition: String,
    pub severity: String,
    pub enabled: bool,
    pub cooldown_seconds: i64,
    pub notify_channels: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateAlertRuleRequest {
    pub name: String,
    pub description: Option<String>,
    pub metric_type: String,
    pub condition: String,
    pub severity: Option<String>,
    pub enabled: Option<bool>,
    pub cooldown_seconds: Option<i64>,
    pub notify_channels: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAlertRuleRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub metric_type: Option<String>,
    pub condition: Option<String>,
    pub severity: Option<String>,
    pub enabled: Option<bool>,
    pub cooldown_seconds: Option<i64>,
    pub notify_channels: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: i64,
    pub rule_id: Option<i64>,
    pub device_id: Option<i64>,
    pub rule_name: String,
    pub device_name: String,
    pub severity: String,
    pub message: String,
    pub status: String,
    pub triggered_at: String,
    pub resolved_at: Option<String>,
    pub acknowledged_by: Option<String>,
    pub acknowledged_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AlertAcknowledgeRequest {
    pub acknowledged_by: String,
}

#[derive(Debug, Serialize)]
pub struct AlertStats {
    pub total: i64,
    pub firing: i64,
    pub acknowledged: i64,
    pub resolved: i64,
    pub by_severity: Vec<SeverityCount>,
}

#[derive(Debug, Serialize)]
pub struct SeverityCount {
    pub severity: String,
    pub count: i64,
}

/// Trait for notification channels — not used as a trait object in HTTP layer
/// but defines the interface for alert notification backends.
pub trait NotifyChannel: Send + Sync {
    fn name(&self) -> &str;
    fn send(&self, alert: &Alert) -> Result<(), String>;
}
