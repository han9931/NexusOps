use crate::database::Database;
use crate::models::wasm_plugin::*;
use sha2::{Sha256, Digest};
use uuid::Uuid;
use std::time::Instant;

#[derive(Clone)]
pub struct WasmEngine {
    db: Database,
}

impl WasmEngine {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn upload(&self, req: WasmPluginUploadRequest) -> Result<WasmPlugin, String> {
        let id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();

        // Compute hash of the WASM bytes
        let mut hasher = Sha256::new();
        hasher.update(req.wasm_bytes_base64.as_bytes());
        let hash = hex::encode(hasher.finalize());

        // Parse simulated exports from the module name
        let exports = vec![
            format!("{}_init", req.name),
            format!("{}_process", req.name),
            format!("{}_shutdown", req.name),
        ];
        let imports = vec!["env.memory".into(), "env.log".into(), "env.get_config".into()];

        let wasm_plugin = WasmPlugin {
            id: id.clone(),
            name: req.name,
            version: req.version,
            description: req.description,
            wasm_module_hash: hash,
            exports: exports.clone(),
            imports,
            memory_limit_kb: req.memory_limit_kb.unwrap_or(65536),
            timeout_ms: req.timeout_ms.unwrap_or(30000),
            enabled: true,
            created_at: now,
        };

        let exports_json = serde_json::to_string(&wasm_plugin.exports).unwrap_or_default();
        let imports_json = serde_json::to_string(&wasm_plugin.imports).unwrap_or_default();

        let conn = self.db.lock();
        conn.execute(
            "INSERT INTO wasm_modules (id, name, version, description, module_hash, exports, imports, memory_limit_kb, timeout_ms, enabled) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 1)",
            rusqlite::params![
                wasm_plugin.id, wasm_plugin.name, wasm_plugin.version,
                wasm_plugin.description, wasm_plugin.wasm_module_hash,
                exports_json, imports_json,
                wasm_plugin.memory_limit_kb as i64, wasm_plugin.timeout_ms as i64
            ],
        )
        .map_err(|e| e.to_string())?;

        Ok(wasm_plugin)
    }

    pub async fn list(&self) -> WasmModuleList {
        let conn = self.db.lock();
        let mut stmt = conn
            .prepare("SELECT id, name, version, module_hash, exports FROM wasm_modules ORDER BY created_at DESC")
            .unwrap();
        let modules: Vec<WasmModuleInfo> = stmt
            .query_map([], |row| {
                let exports_str: String = row.get(4)?;
                Ok(WasmModuleInfo {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    version: row.get(2)?,
                    exports: serde_json::from_str(&exports_str).unwrap_or_default(),
                    hash: row.get(3)?,
                    size_bytes: 0,
                })
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();

        let total = modules.len();
        WasmModuleList { modules, total }
    }

    pub async fn get(&self, id: &str) -> Result<WasmPlugin, String> {
        let conn = self.db.lock();
        let mut stmt = conn
            .prepare("SELECT id, name, version, description, module_hash, exports, imports, memory_limit_kb, timeout_ms, enabled, created_at FROM wasm_modules WHERE id = ?1")
            .map_err(|e| e.to_string())?;
        stmt.query_row([id], |row| {
            let exports_str: String = row.get(5)?;
            let imports_str: String = row.get(6)?;
            Ok(WasmPlugin {
                id: row.get(0)?,
                name: row.get(1)?,
                version: row.get(2)?,
                description: row.get(3)?,
                wasm_module_hash: row.get(4)?,
                exports: serde_json::from_str(&exports_str).unwrap_or_default(),
                imports: serde_json::from_str(&imports_str).unwrap_or_default(),
                memory_limit_kb: row.get(7)?,
                timeout_ms: row.get(8)?,
                enabled: row.get(9)?,
                created_at: row.get(10)?,
            })
        })
        .map_err(|e| format!("WASM module not found: {}", e))
    }

    pub async fn execute(&self, req: WasmExecuteRequest) -> WasmExecuteResult {
        let start = Instant::now();
        let plugin = self.get(&req.plugin_id).await;

        let memory_used = 128; // Simulated memory usage in KB

        let fn_name = req.function.clone();
        match plugin {
            Ok(p) => {
                if !p.enabled {
                    return WasmExecuteResult {
                        plugin_id: p.id,
                        function: req.function,
                        success: false,
                        result: serde_json::Value::Null,
                        error: Some("WASM module is disabled".into()),
                        duration_ms: start.elapsed().as_millis() as u64,
                        memory_used_kb: 0,
                    };
                }

                if !p.exports.contains(&fn_name) {
                    return WasmExecuteResult {
                        plugin_id: p.id,
                        function: req.function,
                        success: false,
                        result: serde_json::Value::Null,
                        error: Some(format!("Function '{}' not exported by module", fn_name)),
                        duration_ms: start.elapsed().as_millis() as u64,
                        memory_used_kb: 0,
                    };
                }

                let result_value = serde_json::json!({
                    "status": "wasm_executed_simulated",
                    "module": p.name,
                    "function": &fn_name,
                    "params": req.parameters,
                    "message": format!("WASM function '{}' simulated successfully", fn_name),
                });

                WasmExecuteResult {
                    plugin_id: p.id,
                    function: req.function,
                    success: true,
                    result: result_value,
                    error: None,
                    duration_ms: start.elapsed().as_millis() as u64,
                    memory_used_kb: memory_used,
                }
            }
            Err(e) => WasmExecuteResult {
                plugin_id: req.plugin_id,
                function: req.function,
                success: false,
                result: serde_json::Value::Null,
                error: Some(e),
                duration_ms: start.elapsed().as_millis() as u64,
                memory_used_kb: 0,
            },
        }
    }

    pub async fn delete(&self, id: &str) -> Result<bool, String> {
        let conn = self.db.lock();
        let affected = conn
            .execute("DELETE FROM wasm_modules WHERE id = ?1", [id])
            .map_err(|e| e.to_string())?;
        Ok(affected > 0)
    }
}
