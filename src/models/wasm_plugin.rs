use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WasmPlugin {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub wasm_module_hash: String,
    pub exports: Vec<String>,
    pub imports: Vec<String>,
    pub memory_limit_kb: u64,
    pub timeout_ms: u64,
    pub enabled: bool,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct WasmPluginUploadRequest {
    pub name: String,
    pub version: String,
    pub description: String,
    pub wasm_bytes_base64: String,
    pub memory_limit_kb: Option<u64>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct WasmExecuteRequest {
    pub plugin_id: String,
    pub function: String,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Serialize)]
pub struct WasmExecuteResult {
    pub plugin_id: String,
    pub function: String,
    pub success: bool,
    pub result: serde_json::Value,
    pub error: Option<String>,
    pub duration_ms: u64,
    pub memory_used_kb: u64,
}

#[derive(Debug, Serialize)]
pub struct WasmModuleInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub exports: Vec<String>,
    pub hash: String,
    pub size_bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct WasmModuleList {
    pub modules: Vec<WasmModuleInfo>,
    pub total: usize,
}
