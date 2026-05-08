use crate::database::Database;
use crate::services::{
    alert_engine::AlertEngine, backup::BackupService, batch_executor::BatchExecutor,
    collector::ResourceCollector, compliance::ComplianceEngine, snmp::SnmpClient,
    ssh_pool::SshPool,
};
use std::sync::Arc;

pub mod routes;

/// Application state shared across all handlers via Axum State extractor.
#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub snmp_client: SnmpClient,
    pub ssh_pool: SshPool,
    pub backup_service: Arc<BackupService>,
    pub alert_engine: Arc<std::sync::Mutex<AlertEngine>>,
    pub compliance_engine: Arc<ComplianceEngine>,
    pub collector: Arc<ResourceCollector>,
    pub batch_executor: Arc<BatchExecutor>,
}

impl AppState {
    pub fn new(db: Database, snmp_client: SnmpClient, ssh_pool: SshPool) -> Self {
        let db_pool = db.pool();
        let backup_service = Arc::new(BackupService::new(db_pool.clone(), ssh_pool.clone()));
        let alert_engine = Arc::new(std::sync::Mutex::new(AlertEngine::new(
            db_pool.clone(),
            snmp_client.clone(),
            2, // debounce_threshold
        )));
        let compliance_engine = Arc::new(ComplianceEngine::new(db_pool.clone()));
        let collector = Arc::new(ResourceCollector::new(db_pool.clone(), snmp_client.clone()));
        let batch_executor = Arc::new(BatchExecutor::new(
            db_pool.clone(),
            snmp_client.clone(),
            ssh_pool.clone(),
            10, // max_concurrency
        ));

        Self {
            db,
            snmp_client,
            ssh_pool,
            backup_service,
            alert_engine,
            compliance_engine,
            collector,
            batch_executor,
        }
    }

    pub fn backup_service(&self) -> &BackupService {
        &self.backup_service
    }

    pub fn alert_engine(&self) -> std::sync::MutexGuard<'_, AlertEngine> {
        self.alert_engine.lock().expect("AlertEngine lock poisoned")
    }

    pub fn compliance_engine(&self) -> &ComplianceEngine {
        &self.compliance_engine
    }

    pub fn collector(&self) -> &ResourceCollector {
        &self.collector
    }

    pub fn batch_executor(&self) -> Arc<BatchExecutor> {
        self.batch_executor.clone()
    }
}
