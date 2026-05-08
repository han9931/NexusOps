use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plugin {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub plugin_type: String,
    pub entry_point: String,
    pub enabled: bool,
    pub config_schema: serde_json::Value,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct PluginRegisterRequest {
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub plugin_type: String,
    pub entry_point: String,
    pub config_schema: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct PluginUpdateRequest {
    pub description: Option<String>,
    pub enabled: Option<bool>,
    pub config_schema: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct PluginList {
    pub plugins: Vec<Plugin>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct PluginExecuteRequest {
    pub plugin_id: String,
    pub action: String,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Serialize)]
pub struct PluginExecuteResult {
    pub plugin_id: String,
    pub plugin_name: String,
    pub action: String,
    pub success: bool,
    pub output: serde_json::Value,
    pub error: Option<String>,
    pub duration_ms: u64,
}
