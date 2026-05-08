use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceSnapshot {
    pub id: i64,
    pub device_id: i64,
    pub device_name: String,
    pub cpu_percent: f64,
    pub memory_percent: f64,
    pub disk_percent: f64,
    pub uptime_seconds: i64,
    pub interfaces_data: String,
    pub collected_at: String,
}

#[derive(Debug, Serialize)]
pub struct ResourceHistory {
    pub device_id: i64,
    pub device_name: String,
    pub snapshots: Vec<ResourceSnapshot>,
    pub avg_cpu: f64,
    pub avg_memory: f64,
    pub max_cpu: f64,
    pub max_memory: f64,
}
