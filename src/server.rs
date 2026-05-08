use crate::db::DbPool;

/// Application state shared across all handlers.
/// Type alias for DbPool (Arc<Mutex<Connection>>).
pub type AppState = DbPool;
