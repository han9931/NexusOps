pub mod routes;

use crate::database::Database;
use crate::services::*;
use std::time::Instant;

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub start_time: Instant,
    pub llm_router: LlmRouter,
    pub diagnosis_engine: DiagnosisEngine,
    pub rag_engine: RagEngine,
    pub config_generator: ConfigGenerator,
    pub alert_correlator: AlertCorrelator,
    pub forecaster: Forecaster,
    pub remediation_engine: RemediationEngine,
}

impl AppState {
    pub fn new(db: Database) -> Self {
        Self {
            llm_router: LlmRouter::new(db.clone()),
            diagnosis_engine: DiagnosisEngine::new(db.clone()),
            rag_engine: RagEngine::new(db.clone()),
            config_generator: ConfigGenerator::new(db.clone()),
            alert_correlator: AlertCorrelator::new(db.clone()),
            forecaster: Forecaster::new(db.clone()),
            remediation_engine: RemediationEngine::new(db.clone()),
            db,
            start_time: Instant::now(),
        }
    }
}
