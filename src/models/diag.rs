use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingResult {
    pub target: String,
    pub sent: i64,
    pub received: i64,
    pub loss_percent: f64,
    pub min_rtt: f64,
    pub avg_rtt: f64,
    pub max_rtt: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracerouteHop {
    pub hop_number: i64,
    pub ip: String,
    pub rtt1: f64,
    pub rtt2: f64,
    pub rtt3: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracerouteResult {
    pub target: String,
    pub hops: Vec<TracerouteHop>,
    pub max_hops: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortScanResult {
    pub host: String,
    pub open_ports: Vec<u16>,
    pub scan_time_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacLookupResult {
    pub mac: String,
    pub vendor: String,
    pub vendor_details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DiagToolType {
    Ping,
    Traceroute,
    PortScan,
    MacLookup,
}

impl std::fmt::Display for DiagToolType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DiagToolType::Ping => write!(f, "ping"),
            DiagToolType::Traceroute => write!(f, "traceroute"),
            DiagToolType::PortScan => write!(f, "port_scan"),
            DiagToolType::MacLookup => write!(f, "mac_lookup"),
        }
    }
}

impl DiagToolType {
    pub fn from_str(s: &str) -> Self {
        match s {
            "ping" => DiagToolType::Ping,
            "traceroute" => DiagToolType::Traceroute,
            "port_scan" => DiagToolType::PortScan,
            "mac_lookup" => DiagToolType::MacLookup,
            _ => DiagToolType::Ping,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagLogEntry {
    pub id: Option<i64>,
    pub tool_type: String,
    pub target: String,
    pub result: serde_json::Value,
    pub executed_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PingRequest {
    pub target: String,
    pub count: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct TracerouteRequest {
    pub target: String,
    pub max_hops: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct PortScanRequest {
    pub target: String,
    pub port_range: Option<String>,
}
