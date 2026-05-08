use crate::database::DbPool;
use crate::models::syslog::SyslogParser;
use tokio::net::UdpSocket;

/// Syslog UDP server that listens on a specified port and stores entries in the database.
pub struct SyslogServer {
    db: DbPool,
    bind_addr: String,
}

impl SyslogServer {
    pub fn new(db: DbPool, bind_addr: &str) -> Self {
        Self {
            db,
            bind_addr: bind_addr.to_string(),
        }
    }

    /// Start the syslog server — runs indefinitely, listening for UDP syslog messages.
    pub async fn start(self) -> Result<(), String> {
        let socket = UdpSocket::bind(&self.bind_addr)
            .await
            .map_err(|e| format!("Failed to bind syslog UDP socket on {}: {}", self.bind_addr, e))?;

        tracing::info!("Syslog server listening on {}", self.bind_addr);

        let mut buf = vec![0u8; 4096];

        loop {
            match socket.recv_from(&mut buf).await {
                Ok((len, addr)) => {
                    let raw = String::from_utf8_lossy(&buf[..len]).to_string();
                    let source_ip = addr.ip().to_string();

                    // Parse the syslog message
                    if let Some((facility, severity, ts, _source, message)) =
                        SyslogParser::parse(&raw)
                    {
                        // Store in DB
                        let db = self.db.clone();
                        let msg = message.clone();
                        let fac = facility.clone();
                        let sev = severity.clone();

                        // We spawn a blocking task for DB write to avoid blocking the async loop
                        tokio::task::spawn_blocking(move || {
                            if let Ok(conn) = db.lock() {
                                let _ = conn.execute(
                                    "INSERT INTO syslog_entries (source_ip, facility, severity, timestamp, message, parsed_data)
                                     VALUES (?1, ?2, ?3, datetime('now'), ?4, '{}')",
                                    rusqlite::params![source_ip, fac, sev, msg],
                                );
                            }
                        });
                    } else {
                        // Store raw message even if parse fails
                        let db = self.db.clone();
                        let msg = raw.clone();
                        tokio::task::spawn_blocking(move || {
                            if let Ok(conn) = db.lock() {
                                let _ = conn.execute(
                                    "INSERT INTO syslog_entries (source_ip, facility, severity, timestamp, message, parsed_data)
                                     VALUES (?1, 'local7', 'info', datetime('now'), ?2, '{}')",
                                    rusqlite::params![source_ip, msg],
                                );
                            }
                        });
                    }
                }
                Err(e) => {
                    tracing::warn!("Syslog recv error: {}", e);
                }
            }
        }
    }
}
