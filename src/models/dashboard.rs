use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct DashboardSummary {
    pub plugins_total: usize,
    pub plugins_enabled: usize,
    pub pipelines_total: usize,
    pub pipelines_running: usize,
    pub notifications_sent_today: u32,
    pub users_total: usize,
    pub system_health: String,
}

#[derive(Debug, Serialize)]
pub struct DashboardMetrics {
    pub cpu_percent: f64,
    pub memory_percent: f64,
    pub disk_percent: f64,
    pub uptime_hours: f64,
    pub active_connections: u32,
}

#[derive(Debug, Serialize)]
pub struct RecentActivity {
    pub events: Vec<ActivityEvent>,
}

#[derive(Debug, Serialize)]
pub struct ActivityEvent {
    pub event_id: String,
    pub event_type: String,
    pub description: String,
    pub timestamp: String,
    pub user: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DashboardWidget {
    pub widget_id: String,
    pub widget_type: String,
    pub title: String,
    pub config: serde_json::Value,
    pub position: WidgetPosition,
}

#[derive(Debug, Serialize)]
pub struct WidgetPosition {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Serialize)]
pub struct DashboardLayout {
    pub widgets: Vec<DashboardWidget>,
}
