use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pipeline {
    pub id: String,
    pub name: String,
    pub description: String,
    pub stages: Vec<PipelineStage>,
    pub trigger: PipelineTrigger,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStage {
    pub stage_id: String,
    pub name: String,
    pub order: usize,
    pub tasks: Vec<PipelineTask>,
    pub on_failure: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineTask {
    pub task_id: String,
    pub name: String,
    pub task_type: String,
    pub config: serde_json::Value,
    pub timeout_seconds: u64,
    pub retry_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PipelineTrigger {
    pub trigger_type: String,
    pub schedule: Option<String>,
    pub webhook_url: Option<String>,
    pub conditions: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct PipelineCreateRequest {
    pub name: String,
    pub description: String,
    pub stages: Vec<PipelineStage>,
    pub trigger: PipelineTrigger,
}

#[derive(Debug, Serialize)]
pub struct PipelineExecution {
    pub execution_id: String,
    pub pipeline_id: String,
    pub pipeline_name: String,
    pub status: String,
    pub current_stage: Option<String>,
    pub stages_progress: Vec<StageProgress>,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct StageProgress {
    pub stage_id: String,
    pub name: String,
    pub status: String,
    pub tasks_completed: usize,
    pub tasks_total: usize,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PipelineExecutionList {
    pub executions: Vec<PipelineExecution>,
}
