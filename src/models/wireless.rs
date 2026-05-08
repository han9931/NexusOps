use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WirelessAp {
    pub id: Option<i64>,
    pub name: String,
    pub model: String,
    pub ip_address: String,
    pub location: String,
    pub status: String,
    pub client_count: i64,
    pub channel: String,
    pub tx_power: i64,
    pub uptime: Option<String>,
    pub last_seen: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WirelessClient {
    pub id: Option<i64>,
    pub ap_id: i64,
    pub mac_address: String,
    pub ip_address: String,
    pub ssid: String,
    pub signal_strength: i64,
    pub connected_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalHeatmap {
    pub grid: Vec<Vec<i64>>,
    pub ap_positions: Vec<HeatmapApPosition>,
    pub width: usize,
    pub height: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeatmapApPosition {
    pub ap_name: String,
    pub x: usize,
    pub y: usize,
}

#[derive(Debug, Deserialize)]
pub struct ApDiscoverRequest {
    pub subnet: String,
}
