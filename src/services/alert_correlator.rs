use crate::database::Database;
use crate::models::{
    Alert, AlertIngestRequest, CorrelationRequest, CorrelationResult,
    AlertGroup,
};
use uuid::Uuid;
use std::time::Instant;
use std::collections::HashMap;

#[derive(Clone)]
pub struct AlertCorrelator {
    db: Database,
}

impl AlertCorrelator {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn ingest(&self, req: AlertIngestRequest) -> Result<Alert, String> {
        let id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        let tags = req.tags.unwrap_or_default();
        let tags_json = serde_json::to_string(&tags).unwrap_or_default();

        let conn = self.db.lock();
        conn.execute(
            "INSERT INTO alerts (id, source, severity, title, description, device_id, metric_name, metric_value, threshold, timestamp, status, tags) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'active', ?11)",
            rusqlite::params![
                id, req.source, req.severity, req.title, req.description,
                req.device_id, req.metric_name, req.metric_value, req.threshold, now, tags_json
            ],
        )
        .map_err(|e| e.to_string())?;

        Ok(Alert {
            id,
            source: req.source,
            severity: req.severity,
            title: req.title,
            description: req.description,
            device_id: req.device_id,
            metric_name: req.metric_name,
            metric_value: req.metric_value,
            threshold: req.threshold,
            timestamp: now,
            status: "active".into(),
            tags,
        })
    }

    pub async fn correlate(&self, req: CorrelationRequest) -> CorrelationResult {
        let start = Instant::now();
        let min_score = req.min_correlation_score.unwrap_or(0.5);

        let alerts = self.get_recent_alerts().await;
        let groups = self.group_and_score_alerts(&alerts, min_score);

        let total_correlated: usize = groups.iter().map(|g| 1 + g.related_alerts.len()).sum();

        CorrelationResult {
            groups,
            total_alerts_correlated: total_correlated,
            correlation_time_ms: start.elapsed().as_millis() as u64,
        }
    }

    pub async fn get_alerts(&self) -> Vec<Alert> {
        self.get_recent_alerts().await
    }

    async fn get_recent_alerts(&self) -> Vec<Alert> {
        let conn = self.db.lock();
        let mut stmt = conn
            .prepare("SELECT id, source, severity, title, description, device_id, metric_name, metric_value, threshold, timestamp, status, tags FROM alerts ORDER BY timestamp DESC LIMIT 100")
            .unwrap();
        stmt.query_map([], |row| {
            let tags_str: String = row.get(11)?;
            Ok(Alert {
                id: row.get(0)?,
                source: row.get(1)?,
                severity: row.get(2)?,
                title: row.get(3)?,
                description: row.get(4)?,
                device_id: row.get(5)?,
                metric_name: row.get(6)?,
                metric_value: row.get(7)?,
                threshold: row.get(8)?,
                timestamp: row.get(9)?,
                status: row.get(10)?,
                tags: serde_json::from_str(&tags_str).unwrap_or_default(),
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect()
    }

    fn group_and_score_alerts(&self, alerts: &[Alert], min_score: f32) -> Vec<AlertGroup> {
        let mut groups: Vec<AlertGroup> = Vec::new();
        let mut used: std::collections::HashSet<String> = std::collections::HashSet::new();

        for alert in alerts {
            if used.contains(&alert.id) {
                continue;
            }

            let mut related: Vec<Alert> = Vec::new();
            for other in alerts {
                if other.id == alert.id || used.contains(&other.id) {
                    continue;
                }
                let score = self.compute_similarity(alert, other);
                if score >= min_score {
                    related.push(other.clone());
                    used.insert(other.id.clone());
                }
            }

            if !related.is_empty() {
                let score = related.iter()
                    .map(|a| self.compute_similarity(alert, a))
                    .fold(0.0f32, |a, b| a + b) / related.len() as f32;
                used.insert(alert.id.clone());
                groups.push(AlertGroup {
                    group_id: Uuid::new_v4().to_string(),
                    root_cause_alert: alert.clone(),
                    related_alerts: related,
                    correlation_score: score,
                    pattern: self.detect_pattern(alert),
                    description: format!("Alerts correlated around source '{}' with severity '{}'", alert.source, alert.severity),
                });
            }
        }

        groups
    }

    fn compute_similarity(&self, a: &Alert, b: &Alert) -> f32 {
        let mut score = 0.0f32;
        let mut factors = 0i32;

        if a.source == b.source { score += 0.4; factors += 1; }
        if a.device_id.is_some() && a.device_id == b.device_id { score += 0.3; factors += 1; }
        if a.metric_name.is_some() && a.metric_name == b.metric_name { score += 0.2; factors += 1; }
        if a.severity == b.severity { score += 0.1; factors += 1; }

        // Tag overlap
        let tag_overlap = a.tags.iter().filter(|t| b.tags.contains(t)).count();
        if tag_overlap > 0 {
            score += 0.1 * (tag_overlap as f32).min(3.0);
            factors += 1;
        }

        if factors > 0 { score } else { 0.0 }
    }

    fn detect_pattern(&self, alert: &Alert) -> String {
        if alert.metric_name.is_some() && alert.threshold.is_some() {
            "threshold_breach".into()
        } else if alert.severity == "critical" {
            "critical_chain".into()
        } else {
            "source_correlation".into()
        }
    }
}
