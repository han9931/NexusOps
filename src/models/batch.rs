use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchTask {
    pub id: i64,
    pub name: String,
    pub task_type: String,
    pub target_devices: String,
    pub params: String,
    pub status: String,
    pub total: i64,
    pub completed: i64,
    pub failed: i64,
    pub result: String,
    pub created_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateBatchTaskRequest {
    pub name: String,
    pub task_type: String,
    pub target_devices: Vec<i64>,
    pub params: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct BatchTaskDetail {
    pub task: BatchTask,
    pub progress_pct: f64,
}
