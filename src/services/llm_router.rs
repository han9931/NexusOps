use crate::database::Database;
use crate::models::{LlmRequest, LlmResponse, ReActStep, DiagnosisRequest, DiagnosisResult};
use uuid::Uuid;
use std::time::Instant;

#[derive(Clone)]
pub struct LlmRouter {
    db: Database,
}

impl LlmRouter {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn route(&self, req: LlmRequest) -> LlmResponse {
        let start = Instant::now();
        let model = req.model.unwrap_or_else(|| "default-v1".into());
        let max_tokens = req.max_tokens.unwrap_or(512);
        let temperature = req.temperature.unwrap_or(0.7);

        let response_text = self.simulate_llm_call(&req.prompt, &model, max_tokens, temperature);

        LlmResponse {
            text: response_text,
            model_used: model,
            tokens_used: req.prompt.len() as u32 / 4 + 10,
            latency_ms: start.elapsed().as_millis() as u64,
        }
    }

    pub async fn diagnose(&self, req: DiagnosisRequest) -> DiagnosisResult {
        let diagnosis_id = Uuid::new_v4().to_string();
        let start = Instant::now();
        let max_steps = req.max_steps.unwrap_or(5);

        let mut steps: Vec<ReActStep> = Vec::new();

        // Step 1: Thought - analyze the incident
        steps.push(ReActStep {
            step_id: 1,
            thought: format!(
                "Analyzing incident: {}. Gathering initial context...",
                &req.incident_description[..req.incident_description.len().min(80)]
            ),
            action: "collect_metrics".into(),
            observation: "Collected CPU, memory, disk, and network metrics from affected systems.".into(),
        });

        // Step 2: Thought - check logs
        if max_steps >= 2 {
            steps.push(ReActStep {
                step_id: 2,
                thought: "Checking system logs for anomalies around the incident time.".into(),
                action: "query_logs".into(),
                observation: "Found elevated error rates and timeout warnings in application logs.".into(),
            });
        }

        // Step 3: Thought - check dependencies
        if max_steps >= 3 {
            steps.push(ReActStep {
                step_id: 3,
                thought: "Examining service dependencies and network connectivity.".into(),
                action: "check_dependencies".into(),
                observation: "Database connection pool showed high latency; upstream API responded normally.".into(),
            });
        }

        // Step 4: Thought - analyze patterns
        if max_steps >= 4 {
            steps.push(ReActStep {
                step_id: 4,
                thought: "Comparing current metrics with historical baselines.".into(),
                action: "compare_baseline".into(),
                observation: "Current CPU utilization is 2.3x above 7-day average. Memory usage is normal.".into(),
            });
        }

        // Step 5: Thought - root cause
        if max_steps >= 5 {
            steps.push(ReActStep {
                step_id: 5,
                thought: "Synthesizing findings to determine root cause.".into(),
                action: "synthesize".into(),
                observation: "Root cause identified: database connection pool exhaustion due to increased query load.".into(),
            });
        }

        let root_cause = "Database connection pool exhaustion caused by a surge in read queries from a deployment at ".to_string()
            + chrono::Utc::now().format("%H:%M UTC").to_string().as_str();

        let recommendations = vec![
            "Increase connection pool size from 20 to 50".into(),
            "Add read replica to distribute query load".into(),
            "Implement query result caching with 60s TTL".into(),
        ];

        DiagnosisResult {
            diagnosis_id,
            root_cause,
            confidence: 0.87,
            steps,
            recommendations,
            duration_ms: start.elapsed().as_millis() as u64,
        }
    }

    fn simulate_llm_call(&self, prompt: &str, model: &str, _max_tokens: u32, _temperature: f32) -> String {
        let prompt_lower = prompt.to_lowercase();

        if prompt_lower.contains("diagnose") || prompt_lower.contains("troubleshoot") {
            format!(
                "[{}] Diagnosis: Based on the analysis, the issue appears to be related to resource saturation. \
                 Check CPU utilization (currently elevated), memory usage (normal), and I/O wait times (slightly above baseline). \
                 Recommended actions: 1) Scale out the affected service, 2) Check for recent deployment changes, \
                 3) Review application logs for error patterns.",
                model
            )
        } else if prompt_lower.contains("config") || prompt_lower.contains("generate") {
            format!(
                "[{}] Config generation initiated. The optimal configuration for your device includes: \
                 interface settings, VLAN configuration, ACL rules, and monitoring thresholds. \
                 Please specify vendor and device type for a complete configuration.",
                model
            )
        } else if prompt_lower.contains("alert") || prompt_lower.contains("correlat") {
            format!(
                "[{}] Alert correlation analysis: Multiple alerts detected from related sources. \
                 The pattern suggests a cascading failure starting from the network layer. \
                 Primary alert appears to be the root cause; secondary alerts are symptomatic.",
                model
            )
        } else if prompt_lower.contains("forecast") || prompt_lower.contains("predict") {
            format!(
                "[{}] Forecast analysis: Based on historical data patterns, the metric shows a {} trend. \
                 Seasonality detected with a 24-hour period. Confidence interval at 95% level calculated. \
                 Expected peak at T+4h with 15% overshoot probability.",
                model,
                if prompt_lower.contains("cpu") { "slightly upward" } else { "stable" }
            )
        } else {
            format!(
                "[{}] I understand you're asking about: '{}'. \
                 As an AIOps assistant, I can help with incident diagnosis, configuration generation, \
                 alert correlation, metric forecasting, and automated remediation. \
                 Please provide more specific details about what you need.",
                model,
                &prompt[..prompt.len().min(60)]
            )
        }
    }
}
