use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct NotificationRequest {
    pub channel: String,
    pub recipient: String,
    pub subject: String,
    pub body: String,
    pub priority: Option<String>,
    pub template_id: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct NotificationResult {
    pub notification_id: String,
    pub channel: String,
    pub recipient: String,
    pub status: String,
    pub sent_at: String,
    pub message_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ChannelConfig {
    pub channel: String,
    pub enabled: bool,
    pub config: serde_json::Value,
    pub daily_limit: Option<u32>,
    pub sent_today: u32,
}

#[derive(Debug, Deserialize)]
pub struct ChannelUpdateRequest {
    pub enabled: Option<bool>,
    pub config: Option<serde_json::Value>,
    pub daily_limit: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct NotificationChannels {
    pub channels: Vec<ChannelConfig>,
}

#[derive(Debug, Serialize)]
pub struct NotificationHistory {
    pub notifications: Vec<NotificationRecord>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct NotificationRecord {
    pub notification_id: String,
    pub channel: String,
    pub recipient: String,
    pub subject: String,
    pub status: String,
    pub sent_at: String,
}

#[derive(Debug, Serialize)]
pub struct NotificationTemplate {
    pub id: String,
    pub name: String,
    pub channel: String,
    pub subject_template: String,
    pub body_template: String,
}

#[derive(Debug, Serialize)]
pub struct NotificationTemplateList {
    pub templates: Vec<NotificationTemplate>,
}
