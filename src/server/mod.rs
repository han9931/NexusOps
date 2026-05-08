pub mod routes;

use crate::database::Database;
use crate::services::*;
use std::time::Instant;

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub start_time: Instant,
    pub plugin_registry: PluginRegistry,
    pub pipeline_engine: PipelineEngine,
    pub wasm_engine: WasmEngine,
    pub notification_manager: NotificationManager,
    pub auth_engine: AuthEngine,
    pub dashboard_service: DashboardService,
}

impl AppState {
    pub fn new(db: Database) -> Self {
        Self {
            plugin_registry: PluginRegistry::new(db.clone()),
            pipeline_engine: PipelineEngine::new(db.clone()),
            wasm_engine: WasmEngine::new(db.clone()),
            notification_manager: NotificationManager::new(db.clone()),
            auth_engine: AuthEngine::new(db.clone()),
            dashboard_service: DashboardService::new(db.clone()),
            db,
            start_time: Instant::now(),
        }
    }
}
