use rusqlite::Connection;
use std::sync::{Arc, Mutex};

/// Shared application state, cloned into every handler.
#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Mutex<Connection>>,
}

pub mod routes;
