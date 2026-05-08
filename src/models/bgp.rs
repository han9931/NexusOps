use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BgpPeer {
    pub id: Option<i64>,
    pub device_id: Option<i64>,
    pub local_as: i64,
    pub remote_as: i64,
    pub peer_ip: String,
    pub state: String,
    pub uptime: Option<String>,
    pub prefixes_received: i64,
    pub last_update: Option<String>,
    pub vendor: String,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BgpRoute {
    pub id: Option<i64>,
    pub peer_id: i64,
    pub prefix: String,
    pub next_hop: String,
    pub as_path: String,
    pub local_pref: i64,
    pub med: i64,
    pub community: String,
    pub origin: String,
    pub timestamp: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrefixChange {
    pub prefix: String,
    pub old_next_hop: String,
    pub new_next_hop: String,
    pub change_type: String,
    pub detected_at: String,
}

#[derive(Debug, Deserialize)]
pub struct BgpCollectRequest {
    pub device_id: i64,
    pub vendor: Option<String>,
}
