use rusqlite::Connection;
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone)]
pub struct Database {
    pool: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn new(path: &str) -> Result<Self, rusqlite::Error> {
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        Ok(Self {
            pool: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn lock(&self) -> MutexGuard<'_, Connection> {
        self.pool.lock().expect("Database mutex poisoned")
    }

    pub fn run_migrations(&self) -> Result<(), rusqlite::Error> {
        let conn = self.lock();
        conn.execute_batch(include_str!("../../database/migrations/001_stage5.sql"))
    }
}
