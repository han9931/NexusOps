use crate::database::DbPool;
use crate::models::ConfigBackup;
use crate::services::ssh_pool::SshPool;
use sha2::{Digest, Sha256};

pub struct BackupService {
    db: DbPool,
    ssh_pool: SshPool,
}

impl BackupService {
    pub fn new(db: DbPool, ssh_pool: SshPool) -> Self {
        Self { db, ssh_pool }
    }

    /// Back up a device's running configuration.
    /// Uses SSH to fetch config, stores in DB with hash + version tracking.
    pub async fn backup_device(
        &self,
        device_id: i64,
        config_type: &str,
    ) -> Result<ConfigBackup, String> {
        let (device_name, host, vendor, status) = {
            let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
            conn.query_row(
                "SELECT name, host, vendor, status FROM devices WHERE id = ?1",
                rusqlite::params![device_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                    ))
                },
            )
            .map_err(|e| format!("Device not found: {}", e))?
        };

        if status == "offline" {
            return Err("Device is offline, cannot back up configuration".to_string());
        }

        // Determine the appropriate config retrieval command based on vendor
        let fetch_cmd = match vendor.to_lowercase().as_str() {
            "cisco" => "show running-config",
            "huawei" => "display current-configuration",
            "juniper" => "show configuration | display set",
            "paloalto" => "show running config",
            "fortinet" => "show full-configuration",
            _ => "show running-config",
        };

        // Use simulated SSH execution
        let (stdout, _stderr) = self
            .ssh_pool
            .execute_simulated(&host, "admin", "password", fetch_cmd, &vendor)
            .await
            .map_err(|e| format!("SSH failed: {}", e))?;

        let config_content = stdout;

        // Compute hash
        let mut hasher = Sha256::new();
        hasher.update(config_content.as_bytes());
        let hash = format!("{:x}", hasher.finalize());

        // Determine next version number
        let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
        let prev_version: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM config_backups WHERE device_id = ?1 AND config_type = ?2",
                rusqlite::params![device_id, config_type],
                |row| row.get(0),
            )
            .unwrap_or(0);

        let version = prev_version + 1;

        // Compute diff from previous backup if it exists
        let diff_from_prev = if prev_version > 0 {
            let prev_content: String = conn
                .query_row(
                    "SELECT content FROM config_backups WHERE device_id = ?1 AND config_type = ?2 AND version = ?3",
                    rusqlite::params![device_id, config_type, prev_version],
                    |row| row.get(0),
                )
                .unwrap_or_default();

            Some(Self::diff_configs(&prev_content, &config_content))
        } else {
            None
        };

        // Store backup
        conn.execute(
            "INSERT INTO config_backups (device_id, config_type, content, hash, version, status, diff_from_prev)
             VALUES (?1, ?2, ?3, ?4, ?5, 'success', ?6)",
            rusqlite::params![
                device_id,
                config_type,
                config_content,
                hash,
                version,
                diff_from_prev,
            ],
        )
        .map_err(|e| format!("Failed to insert backup: {}", e))?;

        let backup_id = conn.last_insert_rowid();

        // Build friendly date string
        let backup_date: String = conn
            .query_row(
                "SELECT backup_date FROM config_backups WHERE id = ?1",
                rusqlite::params![backup_id],
                |row| row.get(0),
            )
            .unwrap_or_default();

        Ok(ConfigBackup {
            id: backup_id,
            device_id,
            device_name,
            config_type: config_type.to_string(),
            content: String::new(), // omit content for list views
            hash,
            version,
            backup_date,
            status: "success".to_string(),
            diff_from_prev,
        })
    }

    /// Simple line-based config diff. Returns a human-readable diff summary.
    pub fn diff_configs(prev: &str, current: &str) -> String {
        let prev_lines: Vec<&str> = prev.lines().collect();
        let curr_lines: Vec<&str> = current.lines().collect();

        let mut diff = String::new();
        let max = prev_lines.len().max(curr_lines.len());

        for i in 0..max {
            let p = prev_lines.get(i);
            let c = curr_lines.get(i);
            match (p, c) {
                (Some(p), Some(c)) if p != c => {
                    diff.push_str(&format!(
                        "L{}: - {}\nL{}: + {}\n",
                        i + 1,
                        p,
                        i + 1,
                        c
                    ));
                }
                (Some(p), None) => {
                    diff.push_str(&format!("L{}: - {}\n", i + 1, p));
                }
                (None, Some(c)) => {
                    diff.push_str(&format!("L{}: + {}\n", i + 1, c));
                }
                _ => {}
            }
        }

        if diff.is_empty() {
            "(no changes)".to_string()
        } else {
            diff
        }
    }

    /// List backups for a device
    pub fn list_backups(
        &self,
        device_id: Option<i64>,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<ConfigBackup>, i64), String> {
        let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;

        let (where_clause, params_vec): (String, Vec<Box<dyn rusqlite::types::ToSql>>) =
            if let Some(did) = device_id {
                (
                    "WHERE cb.device_id = ?1".to_string(),
                    vec![Box::new(did) as Box<dyn rusqlite::types::ToSql>],
                )
            } else {
                (String::new(), vec![])
            };

        let total: i64 = conn
            .query_row(
                &format!(
                    "SELECT COUNT(*) FROM config_backups cb {}",
                    where_clause
                ),
                rusqlite::params_from_iter(params_vec.iter().map(|p| p.as_ref())),
                |row| row.get(0),
            )
            .unwrap_or(0);

        // Rebuild params since they were consumed
        let params_vec2: Vec<Box<dyn rusqlite::types::ToSql>> = if let Some(did) = device_id {
            vec![Box::new(did) as Box<dyn rusqlite::types::ToSql>]
        } else {
            vec![]
        };

        let mut stmt = conn
            .prepare(&format!(
                "SELECT cb.id, cb.device_id, d.name, cb.config_type, '', cb.hash, cb.version,
                        cb.backup_date, cb.status, cb.diff_from_prev
                 FROM config_backups cb
                 JOIN devices d ON d.id = cb.device_id
                 {}
                 ORDER BY cb.backup_date DESC
                 LIMIT ?{} OFFSET ?{}",
                where_clause,
                params_vec2.len() + 1,
                params_vec2.len() + 2,
            ))
            .map_err(|e| format!("Prepare error: {}", e))?;

        let mut all_params: Vec<Box<dyn rusqlite::types::ToSql>> = params_vec2;
        all_params.push(Box::new(limit));
        all_params.push(Box::new(offset));

        let results: Vec<ConfigBackup> = stmt
            .query_map(
                rusqlite::params_from_iter(all_params.iter().map(|p| p.as_ref())),
                |row| {
                    Ok(ConfigBackup {
                        id: row.get(0)?,
                        device_id: row.get(1)?,
                        device_name: row.get(2)?,
                        config_type: row.get(3)?,
                        content: row.get(4)?,
                        hash: row.get(5)?,
                        version: row.get(6)?,
                        backup_date: row.get(7)?,
                        status: row.get(8)?,
                        diff_from_prev: row.get(9)?,
                    })
                },
            )
            .map_err(|e| format!("Query error: {}", e))?
            .filter_map(|r| r.ok())
            .collect();

        Ok((results, total))
    }

    /// Get a single backup with full content
    pub fn get_backup(&self, backup_id: i64) -> Result<ConfigBackup, String> {
        let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;

        conn.query_row(
            "SELECT cb.id, cb.device_id, d.name, cb.config_type, cb.content, cb.hash, cb.version,
                    cb.backup_date, cb.status, cb.diff_from_prev
             FROM config_backups cb
             JOIN devices d ON d.id = cb.device_id
             WHERE cb.id = ?1",
            rusqlite::params![backup_id],
            |row| {
                Ok(ConfigBackup {
                    id: row.get(0)?,
                    device_id: row.get(1)?,
                    device_name: row.get(2)?,
                    config_type: row.get(3)?,
                    content: row.get(4)?,
                    hash: row.get(5)?,
                    version: row.get(6)?,
                    backup_date: row.get(7)?,
                    status: row.get(8)?,
                    diff_from_prev: row.get(9)?,
                })
            },
        )
        .map_err(|e| format!("Backup not found: {}", e))
    }
}
