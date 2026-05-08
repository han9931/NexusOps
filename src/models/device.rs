use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: i64,
    pub name: String,
    pub host: String,
    pub device_type: String,
    pub vendor: String,
    pub model: String,
    pub status: String,
    pub location: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateDeviceRequest {
    pub name: String,
    pub host: String,
    pub device_type: String,
    pub vendor: String,
    pub model: String,
    pub status: Option<String>,
    pub location: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateDeviceRequest {
    pub name: Option<String>,
    pub host: Option<String>,
    pub device_type: Option<String>,
    pub vendor: Option<String>,
    pub model: Option<String>,
    pub status: Option<String>,
    pub location: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DeviceWithInterfaces {
    pub device: Device,
    pub interfaces: Vec<DeviceInterface>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInterface {
    pub id: i64,
    pub device_id: i64,
    pub name: String,
    pub if_type: String,
    pub mac_address: String,
    pub status: String,
    pub speed_mbps: i64,
    pub ip_address: String,
    pub subnet_mask: String,
    pub created_at: String,
}
