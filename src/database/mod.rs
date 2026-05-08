use rusqlite::{Connection, params};
use std::sync::{Arc, Mutex};

pub type DbPool = Arc<Mutex<Connection>>;

pub struct Database {
    pub conn: DbPool,
}

impl Clone for Database {
    fn clone(&self) -> Self {
        Self {
            conn: self.conn.clone(),
        }
    }
}

impl Database {
    pub fn new(path: &str) -> Result<Self, String> {
        let conn = Connection::open(path).map_err(|e| format!("Failed to open DB: {}", e))?;

        // Enable WAL mode and foreign keys
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA foreign_keys=ON;",
        )
        .map_err(|e| format!("Failed to set pragmas: {}", e))?;

        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };

        Ok(db)
    }

    pub fn pool(&self) -> DbPool {
        self.conn.clone()
    }

    pub fn run_migration(&self) -> Result<(), String> {
        let sql = include_str!("../../database/migrations/001_base.sql");
        let conn = self.conn.lock().map_err(|e| format!("Lock error: {}", e))?;
        conn.execute_batch(sql)
            .map_err(|e| format!("Migration failed: {}", e))?;
        tracing::info!("Database migration completed successfully");
        Ok(())
    }

    pub fn conn_lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, String> {
        self.conn.lock().map_err(|e| format!("DB lock error: {}", e))
    }
}
