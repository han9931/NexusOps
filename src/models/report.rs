use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportTemplate {
    pub id: Option<i64>,
    pub name: String,
    pub description: String,
    pub template_html: String,
    pub data_sources: serde_json::Value,
    pub schedule_cron: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentBlock {
    pub block_type: String,
    pub title: String,
    pub content: String,
    pub chart_data: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct GenerateReportRequest {
    pub template_id: i64,
    pub parameters: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct GeneratedReport {
    pub id: i64,
    pub template_name: String,
    pub html: String,
    pub generated_at: String,
}
