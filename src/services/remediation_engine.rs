use crate::database::Database;
use crate::models::{
    RemediationRequest, RemediationPlan, RemediationStep, RemediationResult,
    StepExecutionResult, RemediationHistory, RemediationPlanSummary,
};
use uuid::Uuid;
use std::time::Instant;
use rand::Rng;

#[derive(Clone)]
pub struct RemediationEngine {
    db: Database,
}

impl RemediationEngine {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn generate_plan(&self, req: RemediationRequest) -> RemediationPlan {
        let plan_id = Uuid::new_v4().to_string();
        let mut rng = rand::thread_rng();

        let description_lower = req.incident_description.to_lowercase();
        let is_network = description_lower.contains("network") || description_lower.contains("connectivity");
        let is_disk = description_lower.contains("disk") || description_lower.contains("storage");
        let is_memory = description_lower.contains("memory") || description_lower.contains("ram");
        let is_cpu = description_lower.contains("cpu") || description_lower.contains("processor");

        let mut steps: Vec<RemediationStep> = Vec::new();

        // Step 1: Always verify current state
        steps.push(RemediationStep {
            step_number: 1,
            action: "Verify current system state".into(),
            target: "monitoring_system".into(),
            command: Some("collect_system_metrics.sh".into()),
            rollback_command: None,
            expected_outcome: "Confirm incident severity and scope".into(),
            timeout_seconds: 30,
        });

        // Step 2: Issue-specific action
        if is_network {
            steps.push(RemediationStep {
                step_number: 2,
                action: "Reset network interface".into(),
                target: "network_stack".into(),
                command: Some("ip link set eth0 down && ip link set eth0 up".into()),
                rollback_command: Some("ip link set eth0 up".into()),
                expected_outcome: "Network connectivity restored".into(),
                timeout_seconds: 60,
            });
        } else if is_disk {
            steps.push(RemediationStep {
                step_number: 2,
                action: "Clean temporary files and rotate logs".into(),
                target: "storage".into(),
                command: Some("find /tmp -mtime +7 -delete && logrotate -f /etc/logrotate.conf".into()),
                rollback_command: None,
                expected_outcome: "Free disk space recovered".into(),
                timeout_seconds: 120,
            });
        } else if is_memory {
            steps.push(RemediationStep {
                step_number: 2,
                action: "Identify and restart memory-heavy processes".into(),
                target: "application_server".into(),
                command: Some("systemctl restart high-mem-service.service".into()),
                rollback_command: Some("systemctl start high-mem-service.service".into()),
                expected_outcome: "Memory pressure reduced".into(),
                timeout_seconds: 90,
            });
        } else if is_cpu {
            steps.push(RemediationStep {
                step_number: 2,
                action: "Throttle non-critical processes".into(),
                target: "process_manager".into(),
                command: Some("renice -n 10 -p $(pgrep batch_processor)".into()),
                rollback_command: Some("renice -n 0 -p $(pgrep batch_processor)".into()),
                expected_outcome: "CPU utilization normalized".into(),
                timeout_seconds: 45,
            });
        } else {
            steps.push(RemediationStep {
                step_number: 2,
                action: "Restart affected service".into(),
                target: "service_manager".into(),
                command: Some("systemctl restart affected-service.service".into()),
                rollback_command: Some("systemctl start affected-service.service".into()),
                expected_outcome: "Service restored to operational state".into(),
                timeout_seconds: 60,
            });
        }

        // Step 3: Verify recovery
        steps.push(RemediationStep {
            step_number: 3,
            action: "Verify incident resolution".into(),
            target: "monitoring_system".into(),
            command: Some("verify_health_check.sh".into()),
            rollback_command: None,
            expected_outcome: "All health checks passing".into(),
            timeout_seconds: 30,
        });

        let risk = if req.auto_approve.unwrap_or(false) { "low" } else { "medium" };
        let total_seconds: u64 = steps.iter().map(|s| s.timeout_seconds).sum();

        RemediationPlan {
            plan_id,
            title: format!("Remediation plan for: {}", &req.incident_description[..req.incident_description.len().min(60)]),
            description: req.incident_description,
            steps,
            estimated_duration_seconds: total_seconds,
            risk_level: risk.into(),
            requires_approval: !req.auto_approve.unwrap_or(false),
        }
    }

    pub async fn execute_plan(&self, plan: &RemediationPlan) -> RemediationResult {
        let start = Instant::now();
        let mut executed_steps: Vec<StepExecutionResult> = Vec::new();
        let mut overall_success = true;

        for step in &plan.steps {
            let step_start = Instant::now();
            let success = rand::thread_rng().gen_bool(0.92); // 92% simulated success rate

            let result = StepExecutionResult {
                step_number: step.step_number,
                action: step.action.clone(),
                success,
                output: if success {
                    format!("Step '{}' completed successfully. {}", step.action, step.expected_outcome)
                } else {
                    format!("Step '{}' failed: timeout or unexpected error", step.action)
                },
                error: if success { None } else { Some("Simulated execution failure".into()) },
                duration_ms: step_start.elapsed().as_millis() as u64,
            };

            executed_steps.push(result);

            if !success {
                overall_success = false;
                break;
            }
        }

        // Store result in DB
        let status = if overall_success { "completed" } else { "failed" };
        let conn = self.db.lock();
        conn.execute(
            "INSERT INTO remediations (plan_id, title, status) VALUES (?1, ?2, ?3)",
            rusqlite::params![plan.plan_id, plan.title, status],
        )
        .ok();

        RemediationResult {
            plan_id: plan.plan_id.clone(),
            status: status.into(),
            steps_executed: executed_steps,
            overall_success,
            duration_ms: start.elapsed().as_millis() as u64,
        }
    }

    pub async fn get_history(&self) -> RemediationHistory {
        let conn = self.db.lock();
        let mut stmt = conn
            .prepare("SELECT plan_id, title, status, created_at, executed_at FROM remediations ORDER BY created_at DESC LIMIT 50")
            .unwrap();
        let plans: Vec<RemediationPlanSummary> = stmt
            .query_map([], |row| {
                Ok(RemediationPlanSummary {
                    plan_id: row.get(0)?,
                    title: row.get(1)?,
                    status: row.get(2)?,
                    created_at: row.get(3)?,
                    executed_at: row.get(4)?,
                })
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();

        RemediationHistory { plans }
    }
}
