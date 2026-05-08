use crate::database::DbPool;
use crate::models::Alert;
use crate::services::snmp::SnmpClient;
use std::collections::HashMap;

/// Alert engine: evaluates rules against device metrics,
/// applies debounce and cooldown, and manages alert lifecycle.
pub struct AlertEngine {
    db: DbPool,
    snmp: SnmpClient,
    /// Track last trigger time by (rule_id, device_id) for cooldown
    last_triggered: HashMap<(i64, i64), i64>,
    /// Track consecutive occurrences for debounce
    debounce_counter: HashMap<(i64, i64), i64>,
    debounce_threshold: i64,
}

impl AlertEngine {
    pub fn new(db: DbPool, snmp: SnmpClient, debounce_threshold: i64) -> Self {
        Self {
            db,
            snmp,
            last_triggered: HashMap::new(),
            debounce_counter: HashMap::new(),
            debounce_threshold,
        }
    }

    /// Evaluate all enabled alert rules against all online devices.
    /// Called periodically (every 60s).  Synchronous to allow use inside Mutex.
    pub fn evaluate_all(&mut self) -> Result<Vec<Alert>, String> {
        let rules = self.get_enabled_rules()?;
        let devices = self.get_online_devices()?;
        let now = chrono::Utc::now().timestamp();

        let mut new_alerts: Vec<Alert> = Vec::new();

        for rule in &rules {
            for device in &devices {
                let key = (rule.id, device.0);

                // Check cooldown
                if let Some(&last_time) = self.last_triggered.get(&key) {
                    if now - last_time < rule.cooldown_seconds {
                        continue;
                    }
                }

                // Evaluate condition
                let triggered = match self.evaluate_condition(rule, device) {
                    Ok(v) => v,
                    Err(_) => continue,
                };

                if triggered {
                    // Debounce: require consecutive triggers
                    let count = self.debounce_counter.entry(key).or_insert(0);
                    *count += 1;

                    if *count >= self.debounce_threshold {
                        // Check for existing firing alert for this rule+device
                        let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
                        let existing: bool = conn
                            .query_row(
                                "SELECT COUNT(*) > 0 FROM alerts WHERE rule_id = ?1 AND device_id = ?2 AND status = 'firing'",
                                rusqlite::params![rule.id, device.0],
                                |row| row.get(0),
                            )
                            .unwrap_or(false);

                        if !existing {
                            let message = format!(
                                "{}: {} threshold exceeded on {}",
                                rule.name, rule.metric_type, device.1
                            );

                            conn.execute(
                                "INSERT INTO alerts (rule_id, device_id, severity, message, status)
                                 VALUES (?1, ?2, ?3, ?4, 'firing')",
                                rusqlite::params![rule.id, device.0, rule.severity, message],
                            )
                            .map_err(|e| format!("Failed to create alert: {}", e))?;

                            let alert_id = conn.last_insert_rowid();

                            // Get triggered_at
                            let triggered_at: String = conn
                                .query_row(
                                    "SELECT triggered_at FROM alerts WHERE id = ?1",
                                    rusqlite::params![alert_id],
                                    |row| row.get(0),
                                )
                                .unwrap_or_default();

                            let alert = Alert {
                                id: alert_id,
                                rule_id: Some(rule.id),
                                device_id: Some(device.0),
                                rule_name: rule.name.clone(),
                                device_name: device.1.clone(),
                                severity: rule.severity.clone(),
                                message,
                                status: "firing".to_string(),
                                triggered_at,
                                resolved_at: None,
                                acknowledged_by: None,
                                acknowledged_at: None,
                            };

                            new_alerts.push(alert);
                        }

                        self.last_triggered.insert(key, now);
                        self.debounce_counter.insert(key, 0);
                    }
                } else {
                    // Reset debounce counter if condition no longer met
                    self.debounce_counter.insert(key, 0);

                    // Auto-resolve firing alerts for this rule+device
                    let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
                    conn.execute(
                        "UPDATE alerts SET status = 'resolved', resolved_at = datetime('now')
                         WHERE rule_id = ?1 AND device_id = ?2 AND status = 'firing'",
                        rusqlite::params![rule.id, device.0],
                    )
                    .ok();
                }
            }
        }

        tracing::info!("Alert evaluation complete: {} new alerts", new_alerts.len());
        Ok(new_alerts)
    }

    /// Evaluate a single rule condition against a device's metrics
    fn evaluate_condition(
        &self,
        rule: &AlertRuleRow,
        device: &(i64, String),
    ) -> Result<bool, String> {
        let value = match rule.metric_type.as_str() {
            "cpu_usage" => {
                let res = self.snmp.poll_device_resources_sync(device.0)?;
                res.cpu_percent
            }
            "memory_usage" => {
                let res = self.snmp.poll_device_resources_sync(device.0)?;
                res.memory_percent
            }
            "disk_usage" => {
                let res = self.snmp.poll_device_resources_sync(device.0)?;
                res.disk_percent
            }
            "device_status" => {
                // Check device status from DB
                let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
                let status: String = conn
                    .query_row(
                        "SELECT status FROM devices WHERE id = ?1",
                        rusqlite::params![device.0],
                        |row| row.get(0),
                    )
                    .unwrap_or_default();
                return Ok(rule.condition.contains("offline") && status == "offline");
            }
            "interface_status" => {
                // Check if any interface is down
                let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
                let down_count: i64 = conn
                    .query_row(
                        "SELECT COUNT(*) FROM interfaces WHERE device_id = ?1 AND status = 'down'",
                        rusqlite::params![device.0],
                        |row| row.get(0),
                    )
                    .unwrap_or(0);
                return Ok(down_count > 0);
            }
            _ => return Ok(false),
        };

        // Parse condition like "value > 90", "value > 85"
        let parts: Vec<&str> = rule.condition.split_whitespace().collect();
        if parts.len() >= 3 && parts[0] == "value" {
            let threshold: f64 = parts[2].parse().unwrap_or(100.0);
            match parts[1] {
                ">" => Ok(value > threshold),
                ">=" => Ok(value >= threshold),
                "<" => Ok(value < threshold),
                "<=" => Ok(value <= threshold),
                "==" => Ok((value - threshold).abs() < 0.01),
                _ => Ok(false),
            }
        } else {
            Ok(false)
        }
    }

    /// Acknowledge an alert
    pub fn acknowledge_alert(&self, alert_id: i64, by: &str) -> Result<(), String> {
        let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
        let affected = conn
            .execute(
                "UPDATE alerts SET status = 'acknowledged', acknowledged_by = ?1, acknowledged_at = datetime('now')
                 WHERE id = ?2 AND status = 'firing'",
                rusqlite::params![by, alert_id],
            )
            .map_err(|e| format!("Update failed: {}", e))?;

        if affected == 0 {
            return Err("Alert not found or already acknowledged/resolved".to_string());
        }
        Ok(())
    }

    /// Resolve an alert manually
    pub fn resolve_alert(&self, alert_id: i64) -> Result<(), String> {
        let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
        let affected = conn
            .execute(
                "UPDATE alerts SET status = 'resolved', resolved_at = datetime('now')
                 WHERE id = ?1 AND status IN ('firing', 'acknowledged')",
                rusqlite::params![alert_id],
            )
            .map_err(|e| format!("Update failed: {}", e))?;

        if affected == 0 {
            return Err("Alert not found or already resolved".to_string());
        }
        Ok(())
    }

    fn get_enabled_rules(&self) -> Result<Vec<AlertRuleRow>, String> {
        let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, metric_type, condition, severity, cooldown_seconds
                 FROM alert_rules WHERE enabled = 1",
            )
            .map_err(|e| format!("Prepare error: {}", e))?;

        let rules = stmt
            .query_map([], |row| {
                Ok(AlertRuleRow {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    metric_type: row.get(2)?,
                    condition: row.get(3)?,
                    severity: row.get(4)?,
                    cooldown_seconds: row.get(5)?,
                })
            })
            .map_err(|e| format!("Query error: {}", e))?
            .filter_map(|r| r.ok())
            .collect();

        Ok(rules)
    }

    fn get_online_devices(&self) -> Result<Vec<(i64, String)>, String> {
        let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
        let mut stmt = conn
            .prepare("SELECT id, name FROM devices WHERE status != 'offline'")
            .map_err(|e| format!("Prepare error: {}", e))?;

        let devices = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(|e| format!("Query error: {}", e))?
            .filter_map(|r| r.ok())
            .collect();

        Ok(devices)
    }
}

/// Internal row for alert rule evaluation
struct AlertRuleRow {
    id: i64,
    name: String,
    metric_type: String,
    condition: String,
    severity: String,
    cooldown_seconds: i64,
}
