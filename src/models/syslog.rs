use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyslogEntry {
    pub id: i64,
    pub source_ip: String,
    pub facility: String,
    pub severity: String,
    pub timestamp: String,
    pub message: String,
    pub parsed_data: String,
}

/// A minimal syslog message parser.
/// Parses facility/severity from PRI and extracts timestamp / hostname / message.
pub struct SyslogParser;

impl SyslogParser {
    /// Parse a raw syslog message string.
    /// Returns (facility, severity, timestamp_str, source_ip/identifier, message_body)
    pub fn parse(raw: &str) -> Option<(String, String, String, String, String)> {
        let remainder = if raw.starts_with('<') {
            let end = raw.find('>')?;
            let pri_str = &raw[1..end];
            let pri: u32 = pri_str.parse().ok()?;
            let facility_num = pri / 8;
            let severity_num = pri % 8;
            let facility = Self::facility_name(facility_num);
            let severity = Self::severity_name(severity_num);
            (facility, severity, &raw[end + 1..])
        } else {
            ("local7".to_string(), "info".to_string(), raw)
        };

        let (facility, severity, rest) = remainder;

        // Attempt to parse timestamp
        let body = rest.trim();
        // Simple timestamp: try to get the first 15 chars (traditional syslog MMM DD HH:MM:SS)
        let (ts, source_and_msg) = if body.len() >= 15 {
            let maybe_ts = &body[..15];
            let rest = body[15..].trim();
            (maybe_ts.to_string(), rest.to_string())
        } else {
            (String::new(), body.to_string())
        };

        // Extract source identifier (hostname or IP before first space)
        let parts: Vec<&str> = source_and_msg.splitn(2, ' ').collect();
        let (source, msg) = if parts.len() == 2 {
            (parts[0].to_string(), parts[1].to_string())
        } else {
            ("unknown".to_string(), source_and_msg)
        };

        Some((facility, severity, ts, source, msg))
    }

    fn facility_name(code: u32) -> String {
        let s: &str = match code {
            0 => "kern",
            1 => "user",
            2 => "mail",
            3 => "daemon",
            4 => "auth",
            5 => "syslog",
            6 => "lpr",
            7 => "news",
            8 => "uucp",
            9 => "cron",
            10 => "authpriv",
            11 => "ftp",
            16 => "local0",
            17 => "local1",
            18 => "local2",
            19 => "local3",
            20 => "local4",
            21 => "local5",
            22 => "local6",
            23 => "local7",
            _ => "",
        };
        if s.is_empty() {
            format!("unknown({})", code)
        } else {
            s.to_string()
        }
    }

    fn severity_name(code: u32) -> String {
        let s: &str = match code {
            0 => "emerg",
            1 => "alert",
            2 => "crit",
            3 => "err",
            4 => "warning",
            5 => "notice",
            6 => "info",
            7 => "debug",
            _ => "",
        };
        if s.is_empty() {
            format!("unknown({})", code)
        } else {
            s.to_string()
        }
    }
}
