use crate::database::Database;
use crate::models::dashboard::*;
use crate::services::{
    PluginRegistry, PipelineEngine, NotificationManager, AuthEngine,
};
use uuid::Uuid;

#[derive(Clone)]
pub struct DashboardService {
    db: Database,
}

impl DashboardService {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn get_summary(
        &self,
        plugin_registry: &PluginRegistry,
        pipeline_engine: &PipelineEngine,
        notification_manager: &NotificationManager,
        auth_engine: &AuthEngine,
    ) -> DashboardSummary {
        DashboardSummary {
            plugins_total: plugin_registry.count_total().await,
            plugins_enabled: plugin_registry.count_enabled().await,
            pipelines_total: pipeline_engine.count_total().await,
            pipelines_running: pipeline_engine.count_running().await,
            notifications_sent_today: notification_manager.sent_today_total().await,
            users_total: auth_engine.count_users().await,
            system_health: "healthy".into(),
        }
    }

    pub async fn get_metrics(&self) -> DashboardMetrics {
        DashboardMetrics {
            cpu_percent: 42.5,
            memory_percent: 67.3,
            disk_percent: 55.1,
            uptime_hours: 168.5,
            active_connections: 23,
        }
    }

    pub async fn get_recent_activity(&self, limit: Option<usize>) -> RecentActivity {
        let conn = self.db.lock();
        let limit = limit.unwrap_or(20);
        let mut stmt = conn
            .prepare("SELECT id, event_type, resource_type, resource_id, action, user_id, username, details, timestamp FROM audit_log ORDER BY timestamp DESC LIMIT ?1")
            .unwrap();
        let events: Vec<ActivityEvent> = stmt
            .query_map([limit as i64], |row| {
                let username: String = row.get(6)?;
                let event_type: String = row.get(1)?;
                let resource_type: String = row.get(2)?;
                let action: String = row.get(4)?;
                Ok(ActivityEvent {
                    event_id: row.get(0)?,
                    event_type: event_type.clone(),
                    description: format!("{} performed {} on {}", username, action, resource_type),
                    timestamp: row.get(8)?,
                    user: Some(username),
                })
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();

        RecentActivity { events }
    }

    pub async fn get_layout(&self) -> DashboardLayout {
        let widgets = vec![
            DashboardWidget {
                widget_id: Uuid::new_v4().to_string(),
                widget_type: "system_health".into(),
                title: "System Health".into(),
                config: serde_json::json!({"refresh_interval": 30}),
                position: WidgetPosition { x: 0, y: 0, width: 6, height: 3 },
            },
            DashboardWidget {
                widget_id: Uuid::new_v4().to_string(),
                widget_type: "plugin_status".into(),
                title: "Plugin Status".into(),
                config: serde_json::json!({"refresh_interval": 60, "show_disabled": true}),
                position: WidgetPosition { x: 6, y: 0, width: 6, height: 3 },
            },
            DashboardWidget {
                widget_id: Uuid::new_v4().to_string(),
                widget_type: "pipeline_status".into(),
                title: "Pipeline Executions".into(),
                config: serde_json::json!({"refresh_interval": 30, "max_items": 10}),
                position: WidgetPosition { x: 0, y: 3, width: 6, height: 3 },
            },
            DashboardWidget {
                widget_id: Uuid::new_v4().to_string(),
                widget_type: "notification_stats".into(),
                title: "Notification Statistics".into(),
                config: serde_json::json!({"refresh_interval": 120, "channels": ["email", "slack", "sms"]}),
                position: WidgetPosition { x: 6, y: 3, width: 6, height: 3 },
            },
            DashboardWidget {
                widget_id: Uuid::new_v4().to_string(),
                widget_type: "user_activity".into(),
                title: "Recent User Activity".into(),
                config: serde_json::json!({"refresh_interval": 60, "max_events": 15}),
                position: WidgetPosition { x: 0, y: 6, width: 12, height: 4 },
            },
        ];

        DashboardLayout { widgets }
    }
}
