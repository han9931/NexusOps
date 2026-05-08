use rusqlite::Connection;

mod migration;

/// Initialize the SQLite database: open connection, enable WAL mode,
/// set PRAGMAs, and run all migrations.
pub fn init() -> Result<Connection, Box<dyn std::error::Error>> {
    let conn = Connection::open("nexusops.db")?;

    // Enable WAL mode for better concurrency
    conn.execute_batch("PRAGMA journal_mode = WAL;")?;
    // Enable foreign keys
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    // Set busy timeout to 5 seconds
    conn.execute_batch("PRAGMA busy_timeout = 5000;")?;

    // Run migrations
    migration::run_migrations(&conn)?;

    tracing::info!("Database initialized with WAL mode and all migrations applied");
    Ok(conn)
}
