use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use tracing::info;

pub type DbPool = Arc<Mutex<Connection>>;

pub fn init_db(path: &str) -> DbPool {
    let conn = Connection::open(path).expect("Failed to open database");

    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")
        .expect("Failed to set pragmas");

    info!("Database opened at {}", path);
    Arc::new(Mutex::new(conn))
}

pub fn run_migration(pool: &DbPool) {
    let conn = pool.lock().unwrap();
    let migration_sql = include_str!("migration.sql");
    conn.execute_batch(migration_sql)
        .expect("Failed to run migrations");
    info!("Database migration completed");
}
