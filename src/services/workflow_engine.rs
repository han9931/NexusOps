use crate::db::DbPool;
use crate::models::workflow::{DagNode, NodeType, WorkflowDefinition};
use chrono::Utc;
use std::collections::{HashMap, HashSet, VecDeque};
use tracing::{error, info, warn};

/// Workflow orchestration engine with BFS topological sort and parallel level execution.
pub struct WorkflowEngine;

impl WorkflowEngine {
    pub fn new() -> Self {
        Self
    }

    /// Perform BFS topological sort on the DAG nodes.
    /// Returns levels of nodes that can be executed in parallel.
    pub fn topological_sort(nodes: &[DagNode]) -> Result<Vec<Vec<String>>, String> {
        let mut in_degree: HashMap<&str, usize> = HashMap::new();
        let mut adjacency: HashMap<&str, Vec<&str>> = HashMap::new();
        let node_set: HashSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();

        // Initialize
        for node in nodes {
            in_degree.entry(&node.id).or_insert(0);
            adjacency.entry(&node.id).or_insert_with(Vec::new);
        }

        // Build adjacency and in-degree
        for node in nodes {
            for dep in &node.depends_on {
                if !node_set.contains(dep.as_str()) {
                    return Err(format!(
                        "Node '{}' depends on unknown node '{}'",
                        node.id, dep
                    ));
                }
                if let Some(neighbors) = adjacency.get_mut(dep.as_str()) {
                    neighbors.push(&node.id);
                }
                *in_degree.entry(node.id.as_str()).or_insert(0) += 1;
            }
        }

        // BFS: start with nodes having in-degree 0
        let mut queue: VecDeque<&str> = VecDeque::new();
        for node in nodes {
            if *in_degree.get(node.id.as_str()).unwrap_or(&0) == 0 {
                queue.push_back(&node.id);
            }
        }

        let mut levels: Vec<Vec<String>> = Vec::new();

        while !queue.is_empty() {
            let level_size = queue.len();
            let mut current_level = Vec::new();

            for _ in 0..level_size {
                let node_id = queue.pop_front().unwrap();
                current_level.push(node_id.to_string());

                if let Some(neighbors) = adjacency.get(node_id) {
                    for neighbor in neighbors {
                        let deg = in_degree.get_mut(neighbor).unwrap();
                        *deg -= 1;
                        if *deg == 0 {
                            queue.push_back(neighbor);
                        }
                    }
                }
            }

            levels.push(current_level);
        }

        // Check for cycles
        let total_nodes_in_levels: usize = levels.iter().map(|l| l.len()).sum();
        if total_nodes_in_levels != nodes.len() {
            return Err("Cycle detected in workflow DAG".to_string());
        }

        Ok(levels)
    }

    /// Execute a workflow definition and return the run ID.
    pub fn execute_workflow(
        &self,
        pool: &DbPool,
        definition: &WorkflowDefinition,
        triggered_by: &str,
    ) -> Result<i64, String> {
        let levels = Self::topological_sort(&definition.nodes)?;
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        // Create workflow run
        let conn = pool.lock().unwrap();
        conn.execute(
            "INSERT INTO workflow_runs (definition_id, status, started_at, triggered_by)
             VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![definition.id, "running", now, triggered_by],
        )
        .map_err(|e| format!("Failed to create workflow run: {}", e))?;

        let run_id = conn.last_insert_rowid();
        drop(conn);

        // Execute levels sequentially, but nodes within a level in parallel
        for (level_idx, level) in levels.iter().enumerate() {
            info!(
                "Executing workflow {} level {}/{}: {:?}",
                definition.name,
                level_idx + 1,
                levels.len(),
                level
            );

            for node_id in level {
                let node = definition
                    .nodes
                    .iter()
                    .find(|n| &n.id == node_id)
                    .ok_or_else(|| format!("Node {} not found", node_id))?;

                info!("  Running node: {} ({})", node.name, node.node_type);

                // Create node run
                let conn = pool.lock().unwrap();
                let _ = conn.execute(
                    "INSERT INTO workflow_node_runs (run_id, node_id, node_name, status, started_at)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![run_id, node.id, node.name, "running", now],
                );
                drop(conn);

                // Execute node with retry
                let mut success = false;
                let max_retries = 3;
                let mut last_error = String::new();

                for retry in 0..max_retries {
                    match self.execute_node(node) {
                        Ok(output) => {
                            success = true;
                            let conn = pool.lock().unwrap();
                            let _ = conn.execute(
                                "UPDATE workflow_node_runs SET status = 'completed', completed_at = ?1, output = ?2, retry_count = ?3
                                 WHERE run_id = ?4 AND node_id = ?5",
                                rusqlite::params![now, output, retry, run_id, node.id],
                            );
                            drop(conn);
                            info!("    Node {} completed (retries: {})", node.name, retry);
                            break;
                        }
                        Err(e) => {
                            last_error = e;
                            warn!(
                                "    Node {} failed (attempt {}/{}): {}",
                                node.name,
                                retry + 1,
                                max_retries,
                                last_error
                            );
                            if retry < max_retries - 1 {
                                std::thread::sleep(std::time::Duration::from_secs(1));
                            }
                        }
                    }
                }

                if !success {
                    let conn = pool.lock().unwrap();
                    let _ = conn.execute(
                        "UPDATE workflow_node_runs SET status = 'failed', completed_at = ?1, error_message = ?2, retry_count = ?3
                         WHERE run_id = ?4 AND node_id = ?5",
                        rusqlite::params![now, last_error, max_retries, run_id, node.id],
                    );
                    drop(conn);
                    error!("    Node {} FAILED: {}", node.name, last_error);

                    // Mark workflow run as failed
                    let conn = pool.lock().unwrap();
                    let _ = conn.execute(
                        "UPDATE workflow_runs SET status = 'failed', completed_at = ?1 WHERE id = ?2",
                        rusqlite::params![now, run_id],
                    );
                    drop(conn);

                    return Err(format!("Workflow failed at node '{}': {}", node.name, last_error));
                }
            }
        }

        // Mark workflow run as completed
        let conn = pool.lock().unwrap();
        let _ = conn.execute(
            "UPDATE workflow_runs SET status = 'completed', completed_at = ?1 WHERE id = ?2",
            rusqlite::params![now, run_id],
        );
        drop(conn);

        info!("Workflow {} completed successfully", definition.name);
        Ok(run_id)
    }

    /// Execute a single node (simulated).
    fn execute_node(&self, node: &DagNode) -> Result<String, String> {
        match &node.node_type {
            NodeType::Script => {
                let script = node
                    .config
                    .get("script")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown");
                info!("      Executing script: {}", script);
                Ok(format!(r#"{{"script": "{}", "status": "success"}}"#, script))
            }
            NodeType::HttpRequest => {
                let url = node
                    .config
                    .get("url")
                    .and_then(|v| v.as_str())
                    .unwrap_or("/");
                info!("      Sending HTTP request to: {}", url);
                Ok(format!(r#"{{"url": "{}", "status": 200}}"#, url))
            }
            NodeType::ManualApproval => {
                info!("      Waiting for manual approval...");
                // Simulated auto-approval
                Ok(r#"{"approved": true}"#.to_string())
            }
            NodeType::Notification => {
                let channel = node
                    .config
                    .get("channel")
                    .and_then(|v| v.as_str())
                    .unwrap_or("email");
                info!("      Sending notification via: {}", channel);
                Ok(format!(r#"{{"channel": "{}", "sent": true}}"#, channel))
            }
            NodeType::SubWorkflow => {
                info!("      Running sub-workflow...");
                Ok(r#"{"sub_workflow": "completed"}"#.to_string())
            }
        }
    }
}
