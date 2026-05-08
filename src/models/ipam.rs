use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subnet {
    pub id: i64,
    pub name: String,
    pub network: String,
    pub mask: String,
    pub gateway: String,
    pub vlan_id: Option<i64>,
    pub site: String,
    pub description: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateSubnetRequest {
    pub name: String,
    pub network: String,
    pub mask: String,
    pub gateway: Option<String>,
    pub vlan_id: Option<i64>,
    pub site: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpAddress {
    pub id: i64,
    pub subnet_id: i64,
    pub ip: String,
    pub status: String,
    pub mac_address: String,
    pub hostname: String,
    pub assigned_to: String,
    pub description: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateIpAddressRequest {
    pub subnet_id: i64,
    pub ip: String,
    pub status: Option<String>,
    pub mac_address: Option<String>,
    pub hostname: Option<String>,
    pub assigned_to: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DhcpPool {
    pub id: i64,
    pub subnet_id: i64,
    pub name: String,
    pub start_ip: String,
    pub end_ip: String,
    pub gateway: String,
    pub dns_servers: String,
    pub lease_time: i64,
    pub enabled: bool,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateDhcpPoolRequest {
    pub subnet_id: i64,
    pub name: String,
    pub start_ip: String,
    pub end_ip: String,
    pub gateway: Option<String>,
    pub dns_servers: Option<String>,
    pub lease_time: Option<i64>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct SubnetUsage {
    pub subnet: Subnet,
    pub total_ips: i64,
    pub used_ips: i64,
    pub available_ips: i64,
    pub utilization_pct: f64,
}
