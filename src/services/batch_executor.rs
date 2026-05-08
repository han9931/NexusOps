use crate::database::DbPool;
use crate::models::batch::BatchTask;
use crate::services::snmp::SnmpClient;
use crate::services::ssh_pool::SshPool;
use std::sync::Arc;
use tokio::sync::Semaphore;

/// Batch task executor that runs tasks across multiple devices with concurrency control.
pub struct BatchExecutor {
    db: DbPool,
    snmp: SnmpClient,
    ssh_pool: SshPool,
    semaphore: Arc<Semaphore>,
    max_concurrency: usize,
}

impl BatchExecutor {
    pub fn new(db: DbPool, snmp: SnmpClient, ssh_pool: SshPool, max_concurrency: usize) -> Self {
        Self {
            db,
            snmp,
            ssh_pool,
            semaphore: Arc::new(Semaphore::new(max_concurrency)),
            max_concurrency,
        }
    }

    /// Execute a batch task across target devices.
    pub async fn execute(&self, task_id: i64) -> Result<(), String> {
        // Mark task as running
        {
            let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
            conn.execute(
                "UPDATE batch_tasks SET status = 'running', started_at = datetime('now') WHERE id = ?1",
                rusqlite::params![task_id],
            )
            .map_err(|e| format!("Update error: {}", e))?;
        }

        // Load task details
        let (task_type, target_devices_json, _params_json) = {
            let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
            conn.query_row(
                "SELECT task_type, target_devices, params FROM batch_tasks WHERE id = ?1",
                rusqlite::params![task_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                },
            )
            .map_err(|e| format!("Task not found: {}", e))?
        };

        let target_devices: Vec<i64> =
            serde_json::from_str(&target_devices_json).unwrap_or_default();
        let total = target_devices.len() as i64;

        // Update total
        {
            let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
            conn.execute(
                "UPDATE batch_tasks SET total = ?1 WHERE id = ?2",
                rusqlite::params![total, task_id],
            )
            .map_err(|e| format!("Update error: {}", e))?;
        }

        let mut results: Vec<serde_json::Value> = Vec::new();
        let mut completed = 0i64;
        let mut failed = 0i64;

        // Execute per-device tasks concurrently with semaphore
        let mut handles = Vec::new();

        for device_id in &target_devices {
            let device_id = *device_id;
            let db = self.db.clone();
            let snmp = self.snmp.clone(); // FIXME: SnmpClient needs Clone
            let ssh_pool = self.ssh_pool.clone(); // FIXME: SshPool needs Clone
            let sem = self.semaphore.clone();
            let task_type = task_type.clone();

            let handle = tokio::spawn(async move {
                let _permit = sem.acquire().await.unwrap();

                match task_type.as_str() {
                    "snmp_poll" => match snmp.poll_device_system(device_id).await {
                        Ok(sys_info) => Ok(serde_json::json!({
                            "device_id": device_id,
                            "status": "success",
                            "data": serde_json::to_value(&sys_info).unwrap_or_default()
                        })),
                        Err(e) => Err(format!("SNMP poll failed for device {}: {}", device_id, e)),
                    },
                    "ping_check" => {
                        // Simulated ping check
                        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                        let host: String = {
                            let conn = db.lock().unwrap();
                            conn.query_row(
                                "SELECT host FROM devices WHERE id = ?1",
                                rusqlite::params![device_id],
                                |row| row.get(0),
                            )
                            .unwrap_or_default()
                        };
                        Ok(serde_json::json!({
                            "device_id": device_id,
                            "host": host,
                            "status": "reachable",
                            "latency_ms": 2.5
                        }))
                    }
                    "config_backup" => {
                        // Simulated config backup
                        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
                        Ok(serde_json::json!({
                            "device_id": device_id,
                            "status": "success",
                            "message": "Configuration backed up successfully"
                        }))
                    }
                    _ => Err(format!("Unknown task type: {}", task_type)),
                }
            });

            handles.push(handle);
        }

        // Collect results
        for handle in handles {
            match handle.await {
                Ok(Ok(value)) => {
                    results.push(value);
                    completed += 1;
                }
                Ok(Err(err_msg)) => {
                    results.push(serde_json::json!({"error": err_msg}));
                    failed += 1;
                }
                Err(e) => {
                    results.push(serde_json::json!({"error": format!("Task panic: {}", e)}));
                    failed += 1;
                }
            }

            // Update progress incrementally
            let conn = self.db.lock().unwrap();
            let _ = conn.execute(
                "UPDATE batch_tasks SET completed = ?1, failed = ?2 WHERE id = ?3",
                rusqlite::params![completed, failed, task_id],
            );
        }

        let results_json = serde_json::to_string(&results).unwrap_or_default();

        // Mark task as completed
        {
            let conn = self.db.lock().map_err(|e| format!("DB lock error: {}", e))?;
            conn.execute(
                "UPDATE batch_tasks SET status = 'completed', result = ?1, completed = ?2, failed = ?3, completed_at = datetime('now') WHERE id = ?4",
                rusqlite::params![results_json, completed, failed, task_id],
            )
            .map_err(|e| format!("Update error: {}", e))?;
        }

        tracing::info!(
            "Batch task {} completed: {}/{} success",
            task_id,
            completed,
            total
        );
        Ok(())
    }

    pub fn max_concurrency(&self) -> usize {
        self.max_concurrency
    }
}
