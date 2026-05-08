use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub id: String,
    pub event_type: String,
    pub resource_type: String,
    pub resource_id: String,
    pub action: String,
    pub user_id: String,
    pub username: String,
    pub details: serde_json::Value,
    pub ip_address: String,
    pub user_agent: String,
    pub timestamp: String,
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct AuditQuery {
    pub event_type: Option<String>,
    pub resource_type: Option<String>,
    pub user_id: Option<String>,
    pub action: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub page: Option<usize>,
    pub page_size: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct AuditEventSummary {
    pub total_events: usize,
    pub events_by_type: Vec<EventTypeCount>,
    pub events_by_user: Vec<UserEventCount>,
}

#[derive(Debug, Serialize)]
pub struct EventTypeCount {
    pub event_type: String,
    pub count: usize,
}

#[derive(Debug, Serialize)]
pub struct UserEventCount {
    pub username: String,
    pub count: usize,
}
