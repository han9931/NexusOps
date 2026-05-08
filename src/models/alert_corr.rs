use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: String,
    pub source: String,
    pub severity: String,
    pub title: String,
    pub description: String,
    pub device_id: Option<String>,
    pub metric_name: Option<String>,
    pub metric_value: Option<f64>,
    pub threshold: Option<f64>,
    pub timestamp: String,
    pub status: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct AlertIngestRequest {
    pub source: String,
    pub severity: String,
    pub title: String,
    pub description: String,
    pub device_id: Option<String>,
    pub metric_name: Option<String>,
    pub metric_value: Option<f64>,
    pub threshold: Option<f64>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct CorrelationRequest {
    pub alert_ids: Option<Vec<String>>,
    pub time_window_minutes: Option<i64>,
    pub min_correlation_score: Option<f32>,
}

#[derive(Debug, Serialize)]
pub struct CorrelationResult {
    pub groups: Vec<AlertGroup>,
    pub total_alerts_correlated: usize,
    pub correlation_time_ms: u64,
}

#[derive(Debug, Serialize)]
pub struct AlertGroup {
    pub group_id: String,
    pub root_cause_alert: Alert,
    pub related_alerts: Vec<Alert>,
    pub correlation_score: f32,
    pub pattern: String,
    pub description: String,
}
