use serde::{Deserialize, Serialize};

/// Device row matching the SQL `devices` table columns.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: i64,
    pub name: String,
    pub ip_address: String,
    pub vendor: String,
    pub model: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Query parameters for listing devices with pagination/search/filter.
#[derive(Debug, Deserialize)]
pub struct DeviceFilter {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub search: Option<String>,
    pub vendor: Option<String>,
    pub status: Option<String>,
}

/// Request body for creating a new device.
#[derive(Debug, Deserialize)]
pub struct CreateDeviceRequest {
    pub name: String,
    pub ip_address: String,
    pub vendor: String,
    pub model: String,
    pub status: String,
}

impl CreateDeviceRequest {
    /// Validate request fields. Returns Some(error_message) if invalid.
    pub fn validate(&self) -> Option<String> {
        if self.name.trim().is_empty() {
            return Some("name is required".into());
        }
        if self.ip_address.trim().is_empty() {
            return Some("ip_address is required".into());
        }
        if self.vendor.trim().is_empty() {
            return Some("vendor is required".into());
        }
        if self.model.trim().is_empty() {
            return Some("model is required".into());
        }
        let valid_statuses = ["online", "offline", "warning", "unknown"];
        if !valid_statuses.contains(&self.status.as_str()) {
            return Some(format!(
                "invalid status '{}', must be one of: {:?}",
                self.status, valid_statuses
            ));
        }
        None
    }
}

/// Request body for updating a device (all fields optional).
#[derive(Debug, Deserialize)]
pub struct UpdateDeviceRequest {
    pub name: Option<String>,
    pub ip_address: Option<String>,
    pub vendor: Option<String>,
    pub model: Option<String>,
    pub status: Option<String>,
}

impl UpdateDeviceRequest {
    pub fn validate(&self) -> Option<String> {
        if let Some(ref name) = self.name {
            if name.trim().is_empty() {
                return Some("name must not be empty".into());
            }
        }
        if let Some(ref ip) = self.ip_address {
            if ip.trim().is_empty() {
                return Some("ip_address must not be empty".into());
            }
        }
        if let Some(ref vendor) = self.vendor {
            if vendor.trim().is_empty() {
                return Some("vendor must not be empty".into());
            }
        }
        if let Some(ref model) = self.model {
            if model.trim().is_empty() {
                return Some("model must not be empty".into());
            }
        }
        if let Some(ref status) = self.status {
            let valid_statuses = ["online", "offline", "warning", "unknown"];
            if !valid_statuses.contains(&status.as_str()) {
                return Some(format!(
                    "invalid status '{}', must be one of: {:?}",
                    status, valid_statuses
                ));
            }
        }
        None
    }
}
