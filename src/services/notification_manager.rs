use crate::database::Database;
use crate::models::notification::*;
use uuid::Uuid;
use std::time::Instant;
use std::collections::HashMap;

#[derive(Clone)]
pub struct NotificationManager {
    db: Database,
    channel_limits: HashMap<String, u32>,
}

impl NotificationManager {
    pub fn new(db: Database) -> Self {
        let mut channel_limits = HashMap::new();
        channel_limits.insert("email".into(), 1000u32);
        channel_limits.insert("slack".into(), 500u32);
        channel_limits.insert("webhook".into(), 1000u32);
        channel_limits.insert("sms".into(), 100u32);
        channel_limits.insert("pagerduty".into(), 500u32);

        Self { db, channel_limits }
    }

    pub async fn send(&self, req: NotificationRequest) -> NotificationResult {
        let notification_id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        let start = Instant::now();

        // Validate channel
        let valid_channels = vec!["email", "slack", "webhook", "sms", "pagerduty"];
        let channel = if valid_channels.contains(&req.channel.as_str()) {
            req.channel.clone()
        } else {
            return NotificationResult {
                notification_id,
                channel: req.channel,
                recipient: req.recipient,
                status: "failed:invalid_channel".into(),
                sent_at: now,
                message_id: None,
            };
        };

        // Check daily limit
        let sent_today = self.get_channel_sent_today(&channel).await;
        let limit = self.channel_limits.get(&channel).copied().unwrap_or(100);
        if sent_today >= limit {
            return NotificationResult {
                notification_id,
                channel,
                recipient: req.recipient,
                status: "failed:daily_limit_reached".into(),
                sent_at: now,
                message_id: None,
            };
        }

        // Simulate sending
        let success = match channel.as_str() {
            "email" => self.simulate_email(&req.subject, &req.body),
            "slack" => self.simulate_slack(&req.subject, &req.body),
            "webhook" => self.simulate_webhook(&req.body),
            "sms" => self.simulate_sms(&req.body),
            "pagerduty" => self.simulate_pagerduty(&req.subject, &req.body),
            _ => false,
        };

        let status = if success {
            "sent"
        } else {
            "failed:simulation_error"
        };

        let message_id = if success {
            Some(format!("msg_{}", Uuid::new_v4()))
        } else {
            None
        };

        // Store in DB
        let conn = self.db.lock();
        conn.execute(
            "INSERT INTO notifications (notification_id, channel, recipient, subject, body, status, sent_at, message_id) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![
                notification_id, channel, req.recipient, req.subject, req.body, status, now, message_id
            ],
        )
        .ok();

        NotificationResult {
            notification_id,
            channel,
            recipient: req.recipient,
            status: status.into(),
            sent_at: now,
            message_id,
        }
    }

    pub async fn get_history(&self, channel: Option<&str>, limit: Option<usize>) -> NotificationHistory {
        let conn = self.db.lock();
        let limit = limit.unwrap_or(50);
        let sql_base = "SELECT notification_id, channel, recipient, subject, status, sent_at FROM notifications";
        let records: Vec<NotificationRecord> = if let Some(ch) = channel {
            let mut stmt = conn
                .prepare(&format!("{} WHERE channel = ?1 ORDER BY sent_at DESC LIMIT ?2", sql_base))
                .unwrap();
            stmt.query_map(rusqlite::params![ch, limit as i64], |row| {
                Ok(NotificationRecord {
                    notification_id: row.get(0)?,
                    channel: row.get(1)?,
                    recipient: row.get(2)?,
                    subject: row.get(3)?,
                    status: row.get(4)?,
                    sent_at: row.get(5)?,
                })
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect()
        } else {
            let mut stmt = conn
                .prepare(&format!("{} ORDER BY sent_at DESC LIMIT ?1", sql_base))
                .unwrap();
            stmt.query_map([limit as i64], |row| {
                Ok(NotificationRecord {
                    notification_id: row.get(0)?,
                    channel: row.get(1)?,
                    recipient: row.get(2)?,
                    subject: row.get(3)?,
                    status: row.get(4)?,
                    sent_at: row.get(5)?,
                })
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect()
        };

        let total = records.len();
        NotificationHistory { notifications: records, total }
    }

    pub async fn get_channels(&self) -> NotificationChannels {
        let channels = vec![
            ChannelConfig {
                channel: "email".into(),
                enabled: true,
                config: serde_json::json!({"smtp_server": "smtp.nexusops.local", "port": 587, "use_tls": true}),
                daily_limit: Some(1000),
                sent_today: self.get_channel_sent_today(&"email".to_string()).await,
            },
            ChannelConfig {
                channel: "slack".into(),
                enabled: true,
                config: serde_json::json!({"webhook_url": "https://hooks.slack.com/services/xxx", "channel": "#alerts"}),
                daily_limit: Some(500),
                sent_today: self.get_channel_sent_today(&"slack".to_string()).await,
            },
            ChannelConfig {
                channel: "webhook".into(),
                enabled: true,
                config: serde_json::json!({"url": "https://api.nexusops.local/webhooks/alerts", "method": "POST", "headers": {"Authorization": "Bearer xxx"}}),
                daily_limit: Some(1000),
                sent_today: self.get_channel_sent_today(&"webhook".to_string()).await,
            },
            ChannelConfig {
                channel: "sms".into(),
                enabled: true,
                config: serde_json::json!({"provider": "twilio", "from_number": "+1234567890"}),
                daily_limit: Some(100),
                sent_today: self.get_channel_sent_today(&"sms".to_string()).await,
            },
            ChannelConfig {
                channel: "pagerduty".into(),
                enabled: true,
                config: serde_json::json!({"routing_key": "xxx", "severity_mapping": {"critical": "P1", "warning": "P3"}}),
                daily_limit: Some(500),
                sent_today: self.get_channel_sent_today(&"pagerduty".to_string()).await,
            },
        ];

        NotificationChannels { channels }
    }

    pub async fn get_channel_sent_today(&self, channel: &str) -> u32 {
        let conn = self.db.lock();
        let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
        let mut stmt = conn
            .prepare("SELECT COUNT(*) FROM notifications WHERE channel = ?1 AND sent_at >= ?2")
            .unwrap();
        stmt.query_row(rusqlite::params![channel, today], |row| row.get::<_, i64>(0))
            .unwrap_or(0) as u32
    }

    pub async fn sent_today_total(&self) -> u32 {
        let conn = self.db.lock();
        let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
        conn.query_row(
            "SELECT COUNT(*) FROM notifications WHERE sent_at >= ?1",
            [today],
            |row| row.get::<_, i64>(0),
        )
        .unwrap_or(0) as u32
    }

    fn simulate_email(&self, subject: &str, _body: &str) -> bool {
        !subject.is_empty()
    }

    fn simulate_slack(&self, subject: &str, _body: &str) -> bool {
        !subject.is_empty()
    }

    fn simulate_webhook(&self, _body: &str) -> bool {
        true
    }

    fn simulate_sms(&self, body: &str) -> bool {
        // SMS must have non-empty body
        !body.is_empty()
    }

    fn simulate_pagerduty(&self, subject: &str, _body: &str) -> bool {
        !subject.is_empty()
    }
}
