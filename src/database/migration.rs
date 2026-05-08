use rusqlite::Connection;

/// A single migration with version number and SQL content.
struct Migration {
    version: i32,
    sql: &'static str,
}

/// Returns all migrations in order.
fn all_migrations() -> Vec<Migration> {
    vec![Migration {
        version: 1,
        sql: include_str!("../../database/migrations/001_init.sql"),
    }]
}

/// Run all pending migrations against the given connection.
pub fn run_migrations(conn: &Connection) -> Result<(), Box<dyn std::error::Error>> {
    // Create the migrations tracking table if it doesn't exist
    conn.execute(
        "CREATE TABLE IF NOT EXISTS _migrations (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )?;

    for m in all_migrations() {
        let already_applied: bool = conn
            .query_row(
                "SELECT COUNT(*) > 0 FROM _migrations WHERE version = ?1",
                [m.version],
                |row| row.get(0),
            )
            .unwrap_or(false);

        if !already_applied {
            tracing::info!("Running migration v{}", m.version);
            conn.execute_batch(m.sql)?;
            conn.execute(
                "INSERT INTO _migrations (version) VALUES (?1)",
                [m.version],
            )?;
            tracing::info!("Migration v{} applied successfully", m.version);
        }
    }

    Ok(())
}
