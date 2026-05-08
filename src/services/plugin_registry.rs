use crate::database::Database;
use crate::models::plugin::*;
use uuid::Uuid;
use std::time::Instant;

#[derive(Clone)]
pub struct PluginRegistry {
    db: Database,
}

impl PluginRegistry {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn register(&self, req: PluginRegisterRequest) -> Result<Plugin, String> {
        let id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        let config_schema = req.config_schema.unwrap_or(serde_json::json!({}));

        let plugin = Plugin {
            id: id.clone(),
            name: req.name,
            version: req.version,
            description: req.description,
            author: req.author,
            plugin_type: req.plugin_type,
            entry_point: req.entry_point,
            enabled: true,
            config_schema,
            created_at: now.clone(),
            updated_at: now,
        };

        let conn = self.db.lock();
        let config_json = serde_json::to_string(&plugin.config_schema).unwrap_or_default();
        conn.execute(
            "INSERT INTO plugins (id, name, version, description, author, plugin_type, entry_point, enabled, config_schema) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, ?8)",
            rusqlite::params![
                plugin.id, plugin.name, plugin.version, plugin.description,
                plugin.author, plugin.plugin_type, plugin.entry_point, config_json
            ],
        )
        .map_err(|e| e.to_string())?;

        Ok(plugin)
    }

    pub async fn list(&self) -> PluginList {
        let conn = self.db.lock();
        let mut stmt = conn
            .prepare("SELECT id, name, version, description, author, plugin_type, entry_point, enabled, config_schema, created_at, updated_at FROM plugins ORDER BY created_at DESC")
            .unwrap();
        let plugins: Vec<Plugin> = stmt
            .query_map([], |row| {
                let config_str: String = row.get(8)?;
                Ok(Plugin {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    version: row.get(2)?,
                    description: row.get(3)?,
                    author: row.get(4)?,
                    plugin_type: row.get(5)?,
                    entry_point: row.get(6)?,
                    enabled: row.get(7)?,
                    config_schema: serde_json::from_str(&config_str).unwrap_or_default(),
                    created_at: row.get(9)?,
                    updated_at: row.get(10)?,
                })
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();

        let total = plugins.len();
        PluginList { plugins, total }
    }

    pub async fn get(&self, id: &str) -> Result<Plugin, String> {
        let conn = self.db.lock();
        let mut stmt = conn
            .prepare("SELECT id, name, version, description, author, plugin_type, entry_point, enabled, config_schema, created_at, updated_at FROM plugins WHERE id = ?1")
            .map_err(|e| e.to_string())?;
        stmt.query_row([id], |row| {
            let config_str: String = row.get(8)?;
            Ok(Plugin {
                id: row.get(0)?,
                name: row.get(1)?,
                version: row.get(2)?,
                description: row.get(3)?,
                author: row.get(4)?,
                plugin_type: row.get(5)?,
                entry_point: row.get(6)?,
                enabled: row.get(7)?,
                config_schema: serde_json::from_str(&config_str).unwrap_or_default(),
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        })
        .map_err(|e| format!("Plugin not found: {}", e))
    }

    pub async fn update(&self, id: &str, req: PluginUpdateRequest) -> Result<Plugin, String> {
        let mut plugin = self.get(id).await?;
        let now = chrono::Utc::now().to_rfc3339();

        if let Some(desc) = req.description {
            plugin.description = desc;
        }
        if let Some(enabled) = req.enabled {
            plugin.enabled = enabled;
        }
        if let Some(schema) = req.config_schema {
            plugin.config_schema = schema;
        }
        plugin.updated_at = now;

        let conn = self.db.lock();
        let config_json = serde_json::to_string(&plugin.config_schema).unwrap_or_default();
        conn.execute(
            "UPDATE plugins SET description=?1, enabled=?2, config_schema=?3, updated_at=?4 WHERE id=?5",
            rusqlite::params![
                plugin.description, plugin.enabled as i32, config_json,
                plugin.updated_at, plugin.id
            ],
        )
        .map_err(|e| e.to_string())?;

        Ok(plugin)
    }

    pub async fn delete(&self, id: &str) -> Result<bool, String> {
        let conn = self.db.lock();
        let affected = conn
            .execute("DELETE FROM plugins WHERE id = ?1", [id])
            .map_err(|e| e.to_string())?;
        Ok(affected > 0)
    }

    pub async fn execute(&self, req: PluginExecuteRequest) -> PluginExecuteResult {
        let start = Instant::now();
        let plugin = self.get(&req.plugin_id).await;
        let action = req.action.clone();

        match plugin {
            Ok(p) => PluginExecuteResult {
                plugin_id: p.id.clone(),
                plugin_name: p.name,
                action: req.action,
                success: true,
                output: serde_json::json!({
                    "status": "executed",
                    "message": format!("Plugin action '{}' simulated successfully", action),
                    "params": req.parameters,
                }),
                error: None,
                duration_ms: start.elapsed().as_millis() as u64,
            },
            Err(e) => PluginExecuteResult {
                plugin_id: req.plugin_id,
                plugin_name: "unknown".into(),
                action: req.action,
                success: false,
                output: serde_json::Value::Null,
                error: Some(e),
                duration_ms: start.elapsed().as_millis() as u64,
            },
        }
    }

    pub async fn count_enabled(&self) -> usize {
        let conn = self.db.lock();
        conn.query_row("SELECT COUNT(*) FROM plugins WHERE enabled=1", [], |row| row.get(0))
            .unwrap_or(0)
    }

    pub async fn count_total(&self) -> usize {
        let conn = self.db.lock();
        conn.query_row("SELECT COUNT(*) FROM plugins", [], |row| row.get(0))
            .unwrap_or(0)
    }
}
