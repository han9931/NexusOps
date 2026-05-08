use crate::db::DbPool;
use crate::models::wireless::{HeatmapApPosition, SignalHeatmap, WirelessAp, WirelessClient};
use chrono::Utc;
use rand::Rng;
use tracing::info;

/// Wireless AP/Client manager with simulated discovery and heatmap generation.
pub struct WirelessManager;

impl WirelessManager {
    pub fn new() -> Self {
        Self
    }

    /// Discover APs on a given subnet (simulated).
    pub fn discover_aps(&self, subnet: &str) -> Result<Vec<WirelessAp>, String> {
        let mut rng = rand::thread_rng();
        let ap_count = rng.gen_range(1..=5);
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        let mut aps = Vec::new();
        for i in 0..ap_count {
            let ip_parts: Vec<&str> = subnet.split('.').collect();
            let base = if ip_parts.len() >= 3 {
                format!("{}.{}.{}", ip_parts[0], ip_parts[1], ip_parts[2])
            } else {
                "192.168.100".to_string()
            };

            aps.push(WirelessAp {
                id: None,
                name: format!("AP-{}-{:02}", subnet.replace('.', "-"), i + 1),
                model: "AP-Model-X1".to_string(),
                ip_address: format!("{}.{}", base, 10 + i),
                location: format!("Discovered at {}", now),
                status: "online".to_string(),
                client_count: rng.gen_range(0..=50),
                channel: format!("{}", rng.gen_range(1..=13)),
                tx_power: rng.gen_range(15..=25),
                uptime: Some(format!("{}d {}h", rng.gen_range(1..=365), rng.gen_range(0..=23))),
                last_seen: Some(now.clone()),
                created_at: None,
            });
        }

        info!(
            "Discovered {} access points on subnet {}",
            aps.len(),
            subnet
        );
        Ok(aps)
    }

    /// Collect clients for a specific AP (simulated).
    pub fn collect_clients(&self, ap_id: i64) -> Result<Vec<WirelessClient>, String> {
        let mut rng = rand::thread_rng();
        let client_count = rng.gen_range(0..=30);
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        let mut clients = Vec::new();
        for _i in 0..client_count {
            let mac = format!(
                "aa:bb:cc:{:02x}:{:02x}:{:02x}",
                rng.gen_range(0..=255),
                rng.gen_range(0..=255),
                rng.gen_range(0..=255)
            );

            clients.push(WirelessClient {
                id: None,
                ap_id,
                mac_address: mac,
                ip_address: format!("192.168.100.{}", rng.gen_range(100..=250)),
                ssid: "Corp-WiFi".to_string(),
                signal_strength: -rng.gen_range(30..=85),
                connected_at: Some(now.clone()),
            });
        }

        Ok(clients)
    }

    /// Generate a signal heatmap using Inverse Distance Weighting (IDW) interpolation.
    pub fn generate_heatmap(
        &self,
        aps: &[WirelessAp],
        width: usize,
        height: usize,
    ) -> SignalHeatmap {
        // Place APs evenly on the map
        let mut ap_positions = Vec::new();
        for (i, ap) in aps.iter().enumerate() {
            let x = (i * (width / aps.len().max(1))) + (width / (2 * aps.len().max(1)));
            let y = height / 2;
            ap_positions.push(HeatmapApPosition {
                ap_name: ap.name.clone(),
                x,
                y: y.min(height - 1),
            });
        }

        // Generate grid with IDW interpolation
        let mut grid = vec![vec![0i64; width]; height];

        for py in 0..height {
            for px in 0..width {
                let mut weighted_sum: f64 = 0.0;
                let mut weight_total: f64 = 0.0;

                for ap in &ap_positions {
                    let dx = px as f64 - ap.x as f64;
                    let dy = py as f64 - ap.y as f64;
                    let dist = (dx * dx + dy * dy).sqrt().max(1.0);

                    let weight = 1.0 / (dist * dist);
                    // Simulated signal strength at AP position
                    let signal = -30.0 - dist * 2.0;
                    weighted_sum += signal * weight;
                    weight_total += weight;
                }

                let avg_signal = if weight_total > 0.0 {
                    (weighted_sum / weight_total) as i64
                } else {
                    -90
                };

                grid[py][px] = avg_signal.max(-100).min(-20);
            }
        }

        SignalHeatmap {
            grid,
            ap_positions,
            width,
            height,
        }
    }

    /// Save discovered APs to database.
    pub fn save_aps(pool: &DbPool, aps: &[WirelessAp]) {
        let conn = pool.lock().unwrap();
        for ap in aps {
            let _ = conn.execute(
                "INSERT INTO wireless_aps (name, model, ip_address, location, status, client_count, channel, tx_power, uptime, last_seen)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                rusqlite::params![
                    ap.name,
                    ap.model,
                    ap.ip_address,
                    ap.location,
                    ap.status,
                    ap.client_count,
                    ap.channel,
                    ap.tx_power,
                    ap.uptime,
                    ap.last_seen,
                ],
            );
        }
    }

    /// Save collected clients to database.
    pub fn save_clients(pool: &DbPool, clients: &[WirelessClient]) {
        let conn = pool.lock().unwrap();
        for client in clients {
            let _ = conn.execute(
                "INSERT INTO wireless_clients (ap_id, mac_address, ip_address, ssid, signal_strength)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                rusqlite::params![
                    client.ap_id,
                    client.mac_address,
                    client.ip_address,
                    client.ssid,
                    client.signal_strength,
                ],
            );
        }
    }
}
