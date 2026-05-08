use crate::database::DbPool;
use rand::Rng;
use serde::{Deserialize, Serialize};

/// Simulated SNMP client. In production this would use a real SNMP library.
/// All poll methods are async and return simulated data.
#[derive(Clone)]
pub struct SnmpClient {
    db: DbPool,
}

/// OID map: maps a vendor + metric name to a simulated OID
fn vendor_base_oid(vendor: &str) -> &str {
    match vendor {
        "Cisco" => ".1.3.6.1.4.1.9",
        "Huawei" => ".1.3.6.1.4.1.2011",
        "Juniper" => ".1.3.6.1.4.1.2636",
        "PaloAlto" => ".1.3.6.1.4.1.25461",
        "Fortinet" => ".1.3.6.1.4.1.12356",
        _ => ".1.3.6.1.4.1.0",
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SnmpSystemInfo {
    pub device_id: i64,
    pub host: String,
    pub sys_descr: String,
    pub sys_name: String,
    pub sys_location: String,
    pub sys_uptime: String,
    pub sys_contact: String,
    pub vendor: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SnmpInterfaceInfo {
    pub device_id: i64,
    pub name: String,
    pub if_type: String,
    pub mac_address: String,
    pub admin_status: String,
    pub oper_status: String,
    pub speed_mbps: i64,
    pub in_octets: i64,
    pub out_octets: i64,
    pub ip_address: String,
    pub subnet_mask: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SnmpResourceInfo {
    pub device_id: i64,
    pub cpu_percent: f64,
    pub memory_percent: f64,
    pub disk_percent: f64,
    pub uptime_seconds: i64,
}

impl SnmpClient {
    pub fn new(db: DbPool) -> Self {
        Self { db }
    }

    /// Simulate polling device system info via SNMP
    pub async fn poll_device_system(&self, device_id: i64) -> Result<SnmpSystemInfo, String> {
        let conn = self
            .db
            .lock()
            .map_err(|e| format!("DB lock error: {}", e))?;

        let device: (i64, String, String, String, String) = conn
            .query_row(
                "SELECT id, name, host, vendor, model FROM devices WHERE id = ?1",
                rusqlite::params![device_id],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                    ))
                },
            )
            .map_err(|e| format!("Device not found: {}", e))?;

        let mut rng = rand::thread_rng();
        let uptime_ticks: u64 = rng.gen_range(86_400_00..86_400_00_00); // 1-100 days in hundredths
        let days = uptime_ticks / 8640000;
        let hours = (uptime_ticks % 8640000) / 360000;
        let mins = (uptime_ticks % 360000) / 6000;

        let oid_base = vendor_base_oid(&device.4);

        Ok(SnmpSystemInfo {
            device_id: device.0,
            host: device.2,
            sys_descr: format!("{} {} (simulated)", device.4, device.3),
            sys_name: device.1,
            sys_location: format!("DataCenter R{:02}", rng.gen_range(1..10)),
            sys_uptime: format!("{}d {}h {}m", days, hours, mins),
            sys_contact: "noc@example.com".to_string(),
            vendor: device.4,
            model: device.3,
        })
    }

    /// Simulate polling device interfaces via SNMP
    pub async fn poll_device_interfaces(
        &self,
        device_id: i64,
    ) -> Result<Vec<SnmpInterfaceInfo>, String> {
        let conn = self
            .db
            .lock()
            .map_err(|e| format!("DB lock error: {}", e))?;

        // Check if interfaces already exist in DB
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM interfaces WHERE device_id = ?1",
                rusqlite::params![device_id],
                |row| row.get(0),
            )
            .map_err(|e| format!("Query error: {}", e))?;

        if count > 0 {
            // Return simulated results based on DB records
            let mut stmt = conn
                .prepare("SELECT name, if_type, mac_address, status, speed_mbps, ip_address, subnet_mask FROM interfaces WHERE device_id = ?1")
                .map_err(|e| format!("Prepare error: {}", e))?;

            let results: Vec<SnmpInterfaceInfo> = stmt
                .query_map(rusqlite::params![device_id], |row| {
                    Ok(SnmpInterfaceInfo {
                        device_id,
                        name: row.get(0)?,
                        if_type: row.get(1)?,
                        mac_address: row.get(2)?,
                        admin_status: row.get::<_, String>(3)?,
                        oper_status: row.get::<_, String>(3)?,
                        speed_mbps: row.get(4)?,
                        in_octets: rand::thread_rng().gen_range(1_000_000..100_000_000_000),
                        out_octets: rand::thread_rng().gen_range(1_000_000..100_000_000_000),
                        ip_address: row.get(5)?,
                        subnet_mask: row.get(6)?,
                    })
                })
                .map_err(|e| format!("Query error: {}", e))?
                .filter_map(|r| r.ok())
                .collect();

            return Ok(results);
        }

        // Simulate generic interfaces
        let mut rng = rand::thread_rng();
        let count = rng.gen_range(4..12);
        let mut interfaces = Vec::new();

        for i in 1..=count {
            let mac_octets: [u8; 6] = rng.gen();
            interfaces.push(SnmpInterfaceInfo {
                device_id,
                name: format!("Gi1/0/{}", i),
                if_type: "ethernet".to_string(),
                mac_address: format!(
                    "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
                    mac_octets[0], mac_octets[1], mac_octets[2], mac_octets[3], mac_octets[4], mac_octets[5]
                ),
                admin_status: if rng.gen_bool(0.8) { "up" } else { "down" }.to_string(),
                oper_status: if rng.gen_bool(0.8) { "up" } else { "down" }.to_string(),
                speed_mbps: 1000,
                in_octets: rng.gen_range(1_000_000..100_000_000_000),
                out_octets: rng.gen_range(1_000_000..100_000_000_000),
                ip_address: String::new(),
                subnet_mask: String::new(),
            });
        }

        Ok(interfaces)
    }

    /// Simulate polling resource metrics via SNMP
    pub async fn poll_device_resources(
        &self,
        device_id: i64,
    ) -> Result<SnmpResourceInfo, String> {
        let conn = self
            .db
            .lock()
            .map_err(|e| format!("DB lock error: {}", e))?;

        // Verify device exists
        conn.query_row(
            "SELECT id FROM devices WHERE id = ?1",
            rusqlite::params![device_id],
            |_| Ok(()),
        )
        .map_err(|e| format!("Device not found: {}", e))?;

        let mut rng = rand::thread_rng();

        // Check if device is offline — return zeros if so
        let status: String = conn
            .query_row(
                "SELECT status FROM devices WHERE id = ?1",
                rusqlite::params![device_id],
                |row| row.get(0),
            )
            .unwrap_or_default();

        if status == "offline" {
            return Ok(SnmpResourceInfo {
                device_id,
                cpu_percent: 0.0,
                memory_percent: 0.0,
                disk_percent: 0.0,
                uptime_seconds: 0,
            });
        }

        Ok(SnmpResourceInfo {
            device_id,
            cpu_percent: rng.gen_range(5.0..85.0),
            memory_percent: rng.gen_range(20.0..90.0),
            disk_percent: rng.gen_range(10.0..75.0),
            uptime_seconds: rng.gen_range(86400..8640000),
        })
    }

    /// Synchronous version of poll_device_resources for use where async is not possible.
    pub fn poll_device_resources_sync(
        &self,
        device_id: i64,
    ) -> Result<SnmpResourceInfo, String> {
        let conn = self
            .db
            .lock()
            .map_err(|e| format!("DB lock error: {}", e))?;

        // Verify device exists
        conn.query_row(
            "SELECT id FROM devices WHERE id = ?1",
            rusqlite::params![device_id],
            |_| Ok(()),
        )
        .map_err(|e| format!("Device not found: {}", e))?;

        let mut rng = rand::thread_rng();

        let status: String = conn
            .query_row(
                "SELECT status FROM devices WHERE id = ?1",
                rusqlite::params![device_id],
                |row| row.get(0),
            )
            .unwrap_or_default();

        if status == "offline" {
            return Ok(SnmpResourceInfo {
                device_id,
                cpu_percent: 0.0,
                memory_percent: 0.0,
                disk_percent: 0.0,
                uptime_seconds: 0,
            });
        }

        Ok(SnmpResourceInfo {
            device_id,
            cpu_percent: rng.gen_range(5.0..85.0),
            memory_percent: rng.gen_range(20.0..90.0),
            disk_percent: rng.gen_range(10.0..75.0),
            uptime_seconds: rng.gen_range(86400..8640000),
        })
    }

    /// Retrieve raw OID for vendor-specific metric (simulated)
    pub fn get_vendor_oid(vendor: &str, metric: &str) -> String {
        let base = vendor_base_oid(vendor);
        match metric {
            "cpu_usage" => format!("{}.2.1.1.0", base),
            "memory_usage" => format!("{}.2.1.2.0", base),
            "disk_usage" => format!("{}.2.1.3.0", base),
            "uptime" => format!("{}.2.1.4.0", base),
            "temperature" => format!("{}.2.1.5.0", base),
            _ => format!("{}.9.9.9.0", base),
        }
    }
}
