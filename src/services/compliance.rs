use crate::database::DbPool;
use crate::models::compliance::{ComplianceResult, ComplianceSummary};
use crate::services::ssh_pool::SshPool;

/// Compliance engine: checks device configurations against compliance rules.
pub struct ComplianceEngine {
    db: DbPool,
}

impl ComplianceEngine {
    pub fn new(db: DbPool) -> Self {
        Self { db }
    }

    /// Run all enabled compliance rules against specified devices (or all devices).
    pub async fn check_all(
        &self,
        device_ids: Option<Vec<i64>>,
    ) -> Result<Vec<ComplianceResult>, String> {
        let rules = self.get_enabled_rules()?;
        let devices = self.get_devices(device_ids)?;

        let mut results = Vec::new();

        for rule in &rules {
            for (device_id, device_name) in &devices {
                let result = self.check_rule_against_device(rule, *device_id, device_name);
                results.push(result);

                // Store in DB
                let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;

                // Delete previous result for this rule+device combination
                let _ = conn.execute(
                    "DELETE FROM compliance_results WHERE rule_id = ?1 AND device_id = ?2",
                    rusqlite::params![rule.id, device_id],
                );

                let r = results.last().unwrap();
                let _ = conn.execute(
                    "INSERT INTO compliance_results (rule_id, device_id, status, actual_value, message)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![rule.id, device_id, r.status, r.actual_value, r.message],
                );
            }
        }

        tracing::info!(
            "Compliance check complete: {} results",
            results.len()
        );
        Ok(results)
    }

    fn check_rule_against_device(
        &self,
        rule: &ComplianceRuleRow,
        device_id: i64,
        device_name: &str,
    ) -> ComplianceResult {
        // Simulate checking — in production, this would fetch actual config via SSH
        // and extract the value at config_path
        let (status, actual_value, message) = simulate_compliance_check(rule);

        ComplianceResult {
            id: 0,
            rule_id: rule.id,
            device_id,
            rule_name: rule.name.clone(),
            device_name: device_name.to_string(),
            status,
            actual_value,
            message,
            checked_at: chrono::Utc::now()
                .format("%Y-%m-%d %H:%M:%S")
                .to_string(),
        }
    }

    fn get_enabled_rules(&self) -> Result<Vec<ComplianceRuleRow>, String> {
        let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, category, rule_type, config_path, expected_value, severity
                 FROM compliance_rules WHERE enabled = 1",
            )
            .map_err(|e| format!("Prepare error: {}", e))?;

        let rules = stmt
            .query_map([], |row| {
                Ok(ComplianceRuleRow {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    category: row.get(2)?,
                    rule_type: row.get(3)?,
                    config_path: row.get(4)?,
                    expected_value: row.get(5)?,
                    severity: row.get(6)?,
                })
            })
            .map_err(|e| format!("Query error: {}", e))?
            .filter_map(|r| r.ok())
            .collect();

        Ok(rules)
    }

    fn get_devices(
        &self,
        device_ids: Option<Vec<i64>>,
    ) -> Result<Vec<(i64, String)>, String> {
        let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;

        if let Some(ids) = device_ids {
            if ids.is_empty() {
                return Ok(Vec::new());
            }

            let placeholders: Vec<String> = ids.iter().enumerate().map(|(i, _)| format!("?{}", i + 1)).collect();
            let sql = format!(
                "SELECT id, name FROM devices WHERE id IN ({})",
                placeholders.join(",")
            );

            let mut stmt = conn.prepare(&sql).map_err(|e| format!("Prepare error: {}", e))?;

            let params: Vec<&dyn rusqlite::types::ToSql> = ids
                .iter()
                .map(|id| id as &dyn rusqlite::types::ToSql)
                .collect();

            let devices = stmt
                .query_map(rusqlite::params_from_iter(params), |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })
                .map_err(|e| format!("Query error: {}", e))?
                .filter_map(|r| r.ok())
                .collect();

            Ok(devices)
        } else {
            let mut stmt = conn
                .prepare("SELECT id, name FROM devices")
                .map_err(|e| format!("Prepare error: {}", e))?;

            let devices = stmt
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .map_err(|e| format!("Query error: {}", e))?
                .filter_map(|r| r.ok())
                .collect();

            Ok(devices)
        }
    }

    /// Get compliance summary
    pub fn get_summary(&self) -> Result<ComplianceSummary, String> {
        let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;

        let total: i64 = conn
            .query_row("SELECT COUNT(*) FROM compliance_results", [], |row| {
                row.get(0)
            })
            .unwrap_or(0);

        let pass: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM compliance_results WHERE status = 'pass'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        let fail: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM compliance_results WHERE status = 'fail'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        let error: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM compliance_results WHERE status = 'error'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        let pass_rate = if total > 0 {
            (pass as f64 / total as f64) * 100.0
        } else {
            0.0
        };

        Ok(ComplianceSummary {
            total_checks: total,
            pass,
            fail,
            error,
            pass_rate_pct: (pass_rate * 10.0).round() / 10.0,
        })
    }
}

struct ComplianceRuleRow {
    id: i64,
    name: String,
    category: String,
    rule_type: String,
    config_path: String,
    expected_value: String,
    severity: String,
}

/// Simulate a compliance check. In production, this would fetch actual config
/// and extract the value at the config_path.
fn simulate_compliance_check(rule: &ComplianceRuleRow) -> (String, String, String) {
    // Simulated results based on rule type
    match rule.config_path.as_str() {
        "ssh.version" => ("pass".to_string(), "2".to_string(), "SSH version 2 is configured".to_string()),
        "telnet.enabled" => ("pass".to_string(), "false".to_string(), "Telnet is disabled".to_string()),
        "snmp.version" => {
            // Some devices might not have SNMPv3 configured
            if rule.id % 3 == 0 {
                ("fail".to_string(), "2c".to_string(), "SNMP v2c is configured, v3 required".to_string())
            } else {
                ("pass".to_string(), "3".to_string(), "SNMPv3 is configured".to_string())
            }
        }
        "password.min_length" => {
            if rule.id % 4 == 0 {
                ("fail".to_string(), "8".to_string(), "Minimum password length is 8, expected 12".to_string())
            } else {
                ("pass".to_string(), "12".to_string(), "Password policy meets requirements".to_string())
            }
        }
        "ntp.configured" => {
            if rule.id % 5 == 0 {
                ("fail".to_string(), "false".to_string(), "NTP is not configured".to_string())
            } else {
                ("pass".to_string(), "true".to_string(), "NTP server is configured".to_string())
            }
        }
        "logging.enabled" => ("pass".to_string(), "true".to_string(), "Logging is enabled".to_string()),
        _ => ("pass".to_string(), rule.expected_value.clone(), "Compliant".to_string()),
    }
}
