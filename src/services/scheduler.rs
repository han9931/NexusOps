use crate::db::DbPool;
use crate::models::scheduler::{CronExpr, ScheduledTask};
use chrono::{DateTime, Datelike, Timelike, Utc};
use tokio::time::{interval, Duration};
use tracing::{error, info};

/// Parse a single cron field value. Supports: *, */n, n, n-m, n,m
fn cron_field_matches(field: &str, value: u32) -> bool {
    if field == "*" {
        return true;
    }

    // Handle comma-separated values
    for part in field.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }

        if part.starts_with("*/") {
            // Step value
            let step: u32 = match part[2..].parse() {
                Ok(s) => s,
                Err(_) => return false,
            };
            if step == 0 {
                return false;
            }
            if value % step == 0 {
                return true;
            }
        } else if part.contains('-') {
            // Range
            let range_parts: Vec<&str> = part.split('-').collect();
            if range_parts.len() == 2 {
                let start: u32 = match range_parts[0].parse() {
                    Ok(s) => s,
                    Err(_) => return false,
                };
                let end: u32 = match range_parts[1].parse() {
                    Ok(e) => e,
                    Err(_) => return false,
                };
                if value >= start && value <= end {
                    return true;
                }
            }
        } else {
            // Exact value
            let exact: u32 = match part.parse() {
                Ok(e) => e,
                Err(_) => return false,
            };
            if value == exact {
                return true;
            }
        }
    }

    false
}

/// Check if a cron expression matches a given datetime.
pub fn cron_matches(expr: &CronExpr, dt: &DateTime<Utc>) -> bool {
    cron_field_matches(&expr.minute, dt.minute())
        && cron_field_matches(&expr.hour, dt.hour())
        && cron_field_matches(&expr.day_of_month, dt.day())
        && cron_field_matches(&expr.month, dt.month())
        && cron_field_matches(&expr.day_of_week, dt.weekday().number_from_sunday())
}

/// Calculate the next run time for a cron expression after a given time.
/// This is a simplified implementation that increments minute by minute.
pub fn calculate_next_run(expr: &CronExpr, after: &DateTime<Utc>) -> Option<DateTime<Utc>> {
    let mut candidate = *after + chrono::Duration::minutes(1);
    // Search up to 1 year ahead
    let max_search = *after + chrono::Duration::days(366);

    while candidate <= max_search {
        if cron_matches(expr, &candidate) {
            return Some(candidate);
        }
        candidate = candidate + chrono::Duration::minutes(1);
    }

    None
}

/// Update the next_run field for a task in the database.
pub fn update_next_run(pool: &DbPool, task_id: i64, next_run: &DateTime<Utc>) {
    let conn = pool.lock().unwrap();
    let next_run_str = next_run.format("%Y-%m-%d %H:%M:%S").to_string();
    let _ = conn.execute(
        "UPDATE scheduled_tasks SET next_run = ?1, updated_at = datetime('now') WHERE id = ?2",
        rusqlite::params![next_run_str, task_id],
    );
}

/// Update last_run for a task.
pub fn update_last_run(pool: &DbPool, task_id: i64) {
    let conn = pool.lock().unwrap();
    let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let _ = conn.execute(
        "UPDATE scheduled_tasks SET last_run = ?1, updated_at = datetime('now') WHERE id = ?2",
        rusqlite::params![now, task_id],
    );
}

/// Fetch all enabled tasks.
pub fn fetch_enabled_tasks(pool: &DbPool) -> Vec<ScheduledTask> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, name, description, cron_expr, task_type, task_config, enabled,
                    last_run, next_run, created_at, updated_at
             FROM scheduled_tasks WHERE enabled = 1",
        )
        .unwrap();

    let tasks = stmt
        .query_map([], |row| {
            Ok(ScheduledTask {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                description: row.get(2)?,
                cron_expr: row.get(3)?,
                task_type: row.get(4)?,
                task_config: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                enabled: row.get::<_, i64>(6)? != 0,
                last_run: row.get(7)?,
                next_run: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    tasks
}

/// Background task runner loop. Runs every 30 seconds, checks for tasks due to run.
pub async fn start_scheduler(pool: DbPool) {
    info!("Scheduler started");

    let mut ticker = interval(Duration::from_secs(30));

    // Initialize next_run for all enabled tasks
    {
        let tasks = fetch_enabled_tasks(&pool);
        let now = Utc::now();
        for task in &tasks {
            if let Some(id) = task.id {
                if let Ok(expr) = CronExpr::parse(&task.cron_expr) {
                    if let Some(next) = calculate_next_run(&expr, &now) {
                        update_next_run(&pool, id, &next);
                    }
                }
            }
        }
    }

    loop {
        ticker.tick().await;
        let now = Utc::now();
        let now_str = now.format("%Y-%m-%d %H:%M:%S").to_string();

        let tasks = fetch_enabled_tasks(&pool);
        for task in &tasks {
            if let Some(id) = task.id {
                if let Some(ref next_run_str) = task.next_run {
                    if next_run_str <= &now_str {
                        info!("Executing scheduled task: {} (id={})", task.name, id);
                        match execute_task(task) {
                            Ok(_) => info!("Task {} completed successfully", task.name),
                            Err(e) => error!("Task {} failed: {}", task.name, e),
                        }

                        update_last_run(&pool, id);

                        if let Ok(expr) = CronExpr::parse(&task.cron_expr) {
                            if let Some(next) = calculate_next_run(&expr, &now) {
                                update_next_run(&pool, id, &next);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Execute a single scheduled task.
fn execute_task(task: &ScheduledTask) -> Result<(), String> {
    match task.task_type.as_str() {
        "backup" => {
            info!("Running backup task: {}", task.name);
            // Simulated backup
            Ok(())
        }
        "bgp_check" => {
            info!("Running BGP check task: {}", task.name);
            // Simulated BGP check
            Ok(())
        }
        "report" => {
            info!("Running report task: {}", task.name);
            // Simulated report generation
            Ok(())
        }
        other => Err(format!("Unknown task type: {}", other)),
    }
}
