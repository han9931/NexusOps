use crate::database::Database;
use crate::models::pipeline::*;
use uuid::Uuid;
use std::time::Instant;
use std::collections::HashMap;

#[derive(Clone)]
pub struct PipelineEngine {
    db: Database,
}

impl PipelineEngine {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, req: PipelineCreateRequest) -> Result<Pipeline, String> {
        let id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        let stages_json = serde_json::to_string(&req.stages).unwrap_or_default();
        let trigger_json = serde_json::to_string(&req.trigger).unwrap_or_default();

        let pipeline = Pipeline {
            id: id.clone(),
            name: req.name,
            description: req.description,
            stages: req.stages,
            trigger: req.trigger,
            status: "active".into(),
            created_at: now.clone(),
            updated_at: now,
        };

        let conn = self.db.lock();
        conn.execute(
            "INSERT INTO pipelines (id, name, description, stages, trigger, status) VALUES (?1, ?2, ?3, ?4, ?5, 'active')",
            rusqlite::params![pipeline.id, pipeline.name, pipeline.description, stages_json, trigger_json],
        )
        .map_err(|e| e.to_string())?;

        Ok(pipeline)
    }

    pub async fn list(&self) -> Vec<Pipeline> {
        let conn = self.db.lock();
        let mut stmt = conn
            .prepare("SELECT id, name, description, stages, trigger, status, created_at, updated_at FROM pipelines ORDER BY created_at DESC")
            .unwrap();
        stmt.query_map([], |row| {
            let stages_str: String = row.get(3)?;
            let trigger_str: String = row.get(4)?;
            Ok(Pipeline {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                stages: serde_json::from_str(&stages_str).unwrap_or_default(),
                trigger: serde_json::from_str(&trigger_str).unwrap_or_default(),
                status: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect()
    }

    pub async fn get(&self, id: &str) -> Result<Pipeline, String> {
        let conn = self.db.lock();
        let mut stmt = conn
            .prepare("SELECT id, name, description, stages, trigger, status, created_at, updated_at FROM pipelines WHERE id = ?1")
            .map_err(|e| e.to_string())?;
        stmt.query_row([id], |row| {
            let stages_str: String = row.get(3)?;
            let trigger_str: String = row.get(4)?;
            Ok(Pipeline {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                stages: serde_json::from_str(&stages_str).unwrap_or_default(),
                trigger: serde_json::from_str(&trigger_str).unwrap_or_default(),
                status: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })
        .map_err(|e| format!("Pipeline not found: {}", e))
    }

    pub async fn delete(&self, id: &str) -> Result<bool, String> {
        let conn = self.db.lock();
        let affected = conn
            .execute("DELETE FROM pipelines WHERE id = ?1", [id])
            .map_err(|e| e.to_string())?;
        Ok(affected > 0)
    }

    pub async fn execute(&self, pipeline_id: &str) -> Result<PipelineExecution, String> {
        let pipeline = self.get(pipeline_id).await?;
        let execution_id = Uuid::new_v4().to_string();
        let start = Instant::now();
        let now = chrono::Utc::now().to_rfc3339();

        let mut stages_progress: Vec<StageProgress> = pipeline
            .stages
            .iter()
            .map(|s| StageProgress {
                stage_id: s.stage_id.clone(),
                name: s.name.clone(),
                status: "pending".into(),
                tasks_completed: 0,
                tasks_total: s.tasks.len(),
                started_at: None,
                finished_at: None,
            })
            .collect();

        // Simulate executing stages
        for i in 0..stages_progress.len() {
            if i > 0 {
                stages_progress[i - 1].status = "completed".into();
                stages_progress[i - 1].finished_at = Some(chrono::Utc::now().to_rfc3339());
            }
            stages_progress[i].status = "running".into();
            stages_progress[i].started_at = Some(chrono::Utc::now().to_rfc3339());
            stages_progress[i].tasks_completed = stages_progress[i].tasks_total;
        }
        // Mark last stage as completed
        if let Some(last) = stages_progress.last_mut() {
            last.status = "completed".into();
            last.finished_at = Some(chrono::Utc::now().to_rfc3339());
        }

        let duration = start.elapsed().as_millis() as u64;

        // Store execution in DB
        let conn = self.db.lock();
        conn.execute(
            "INSERT INTO pipeline_executions (execution_id, pipeline_id, pipeline_name, status, duration_ms) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![execution_id, pipeline.id, pipeline.name, "completed", duration as i64],
        )
        .ok();

        Ok(PipelineExecution {
            execution_id,
            pipeline_id: pipeline.id,
            pipeline_name: pipeline.name,
            status: "completed".into(),
            current_stage: None,
            stages_progress,
            started_at: now,
            finished_at: Some(chrono::Utc::now().to_rfc3339()),
            duration_ms: Some(duration),
        })
    }

    pub async fn get_executions(&self) -> PipelineExecutionList {
        let conn = self.db.lock();
        let mut stmt = conn
            .prepare("SELECT execution_id, pipeline_id, pipeline_name, status, started_at, finished_at, duration_ms FROM pipeline_executions ORDER BY started_at DESC LIMIT 50")
            .unwrap();
        let executions: Vec<PipelineExecution> = stmt
            .query_map([], |row| {
                Ok(PipelineExecution {
                    execution_id: row.get(0)?,
                    pipeline_id: row.get(1)?,
                    pipeline_name: row.get(2)?,
                    status: row.get(3)?,
                    current_stage: None,
                    stages_progress: vec![],
                    started_at: row.get(4)?,
                    finished_at: row.get(5)?,
                    duration_ms: row.get(6)?,
                })
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();

        PipelineExecutionList { executions }
    }

    pub async fn count_running(&self) -> usize {
        0 // Simulated: no pipelines actually running in background
    }

    pub async fn count_total(&self) -> usize {
        let conn = self.db.lock();
        conn.query_row("SELECT COUNT(*) FROM pipelines", [], |row| row.get(0))
            .unwrap_or(0)
    }
}
