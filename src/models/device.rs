use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: Option<i64>,
    pub name: String,
    pub hostname: String,
    pub ip_address: String,
    pub device_type: String,
    pub vendor: String,
    pub model: String,
    pub status: String,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DeviceQuery {
    pub vendor: Option<String>,
    pub device_type: Option<String>,
    pub status: Option<String>,
}
