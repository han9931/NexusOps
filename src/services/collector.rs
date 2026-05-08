use crate::database::DbPool;
use crate::models::resource::ResourceSnapshot;
use crate::services::snmp::SnmpClient;

/// Resource collector that periodically polls device resource metrics via SNMP
/// and stores snapshots in the database.
pub struct ResourceCollector {
    db: DbPool,
    snmp: SnmpClient,
}

impl ResourceCollector {
    pub fn new(db: DbPool, snmp: SnmpClient) -> Self {
        Self { db, snmp }
    }

    /// Collect resource metrics from all online devices.
    /// Called periodically (every 300s).
    pub async fn collect_all(&self) -> Result<Vec<ResourceSnapshot>, String> {
        let devices = self.get_online_devices()?;
        let mut snapshots = Vec::new();

        for (device_id, device_name) in devices {
            // Poll interfaces BEFORE acquiring db lock (to avoid holding lock across await)
            let interfaces_data = match self.snmp.poll_device_interfaces(device_id).await {
                Ok(ifaces) => {
                    serde_json::to_string(&ifaces).unwrap_or_else(|_| "[]".to_string())
                }
                Err(_) => "[]".to_string(),
            };

            match self.snmp.poll_device_resources(device_id).await {
                Ok(res) => {
                    let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;

                    let cpu = (res.cpu_percent * 10.0).round() / 10.0;
                    let mem = (res.memory_percent * 10.0).round() / 10.0;
                    let disk = (res.disk_percent * 10.0).round() / 10.0;

                    conn.execute(
                        "INSERT INTO resource_snapshots (device_id, cpu_percent, memory_percent, disk_percent, uptime_seconds, interfaces_data)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        rusqlite::params![
                            device_id,
                            cpu,
                            mem,
                            disk,
                            res.uptime_seconds,
                            interfaces_data,
                        ],
                    )
                    .map_err(|e| format!("Insert snapshot error: {}", e))?;

                    let snap_id = conn.last_insert_rowid();

                    let collected_at: String = conn
                        .query_row(
                            "SELECT collected_at FROM resource_snapshots WHERE id = ?1",
                            rusqlite::params![snap_id],
                            |row| row.get(0),
                        )
                        .unwrap_or_default();

                    snapshots.push(ResourceSnapshot {
                        id: snap_id,
                        device_id,
                        device_name,
                        cpu_percent: cpu,
                        memory_percent: mem,
                        disk_percent: disk,
                        uptime_seconds: res.uptime_seconds,
                        interfaces_data,
                        collected_at,
                    });

                    // Prune old snapshots (keep last 1000 per device)
                    let _ = conn.execute(
                        "DELETE FROM resource_snapshots WHERE device_id = ?1 AND id NOT IN (
                            SELECT id FROM resource_snapshots WHERE device_id = ?1
                            ORDER BY collected_at DESC LIMIT 1000
                        )",
                        rusqlite::params![device_id],
                    );
                }
                Err(e) => {
                    tracing::warn!(
                        "Failed to collect resources for device {} ({}): {}",
                        device_id,
                        device_name,
                        e
                    );
                }
            }
        }

        tracing::info!(
            "Resource collection complete: {} devices polled",
            snapshots.len()
        );
        Ok(snapshots)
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
