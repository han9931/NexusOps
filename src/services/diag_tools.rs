use crate::db::DbPool;
use crate::models::diag::{MacLookupResult, PingResult, PortScanResult, TracerouteHop, TracerouteResult};
use rand::Rng;
use tracing::info;

/// Network diagnostic tools: ping, traceroute, port scan, MAC vendor lookup.
pub struct DiagTools;

impl DiagTools {
    pub fn new() -> Self {
        Self
    }

    /// Execute a ping to the target (simulated).
    pub fn ping(&self, target: &str, count: i64) -> PingResult {
        let mut rng = rand::thread_rng();
        let sent = count;
        let received = rng.gen_range((count * 8 / 10)..=count);
        let loss = if sent > 0 {
            ((sent - received) as f64 / sent as f64) * 100.0
        } else {
            0.0
        };

        let base_rtt = rng.gen_range(0.5..=5.0);
        let min_rtt = base_rtt * 0.8;
        let max_rtt = base_rtt * 2.5;
        let avg_rtt = base_rtt * 1.3;

        info!(
            "Ping {} - sent:{}, received:{}, loss:{:.1}%, avg:{:.2}ms",
            target, sent, received, loss, avg_rtt
        );

        PingResult {
            target: target.to_string(),
            sent,
            received,
            loss_percent: loss,
            min_rtt,
            avg_rtt,
            max_rtt,
        }
    }

    /// Execute a traceroute to the target (simulated).
    pub fn traceroute(&self, target: &str, max_hops: i64) -> TracerouteResult {
        let mut rng = rand::thread_rng();
        let hop_count = rng.gen_range(3..=max_hops.min(30));
        let mut hops = Vec::new();

        for i in 1..=hop_count {
            let base_rtt = rng.gen_range(0.3..=10.0);
            let octet3 = rng.gen_range(1..=254);
            let octet4 = rng.gen_range(1..=254);

            hops.push(TracerouteHop {
                hop_number: i,
                ip: format!("10.{}.{}.{}", rng.gen_range(0..=255), octet3, octet4),
                rtt1: base_rtt,
                rtt2: base_rtt * (0.9 + rng.gen_range(0.0..=0.3)),
                rtt3: base_rtt * (0.9 + rng.gen_range(0.0..=0.5)),
            });
        }

        info!("Traceroute {} - {} hops", target, hops.len());

        TracerouteResult {
            target: target.to_string(),
            hops,
            max_hops,
        }
    }

    /// Execute a port scan on the target (simulated).
    pub fn port_scan(&self, target: &str, port_range: Option<&str>) -> PortScanResult {
        let mut rng = rand::thread_rng();
        let open_ports: Vec<u16> = match port_range {
            Some("common") | None => {
                let common_ports = vec![22, 80, 443, 8080, 8443, 3306, 5432, 6379];
                let count = rng.gen_range(0..=common_ports.len());
                common_ports[..count].to_vec()
            }
            Some(range) => {
                // Parse range like "1-1000"
                let parts: Vec<&str> = range.split('-').collect();
                if parts.len() == 2 {
                    if let (Ok(start), Ok(end)) = (parts[0].parse::<u16>(), parts[1].parse::<u16>())
                    {
                        let count = rng.gen_range(0..=5);
                        (0..count)
                            .map(|_| rng.gen_range(start..=end))
                            .collect()
                    } else {
                        Vec::new()
                    }
                } else {
                    Vec::new()
                }
            }
        };

        info!(
            "Port scan {} - {} open ports",
            target,
            open_ports.len()
        );

        PortScanResult {
            host: target.to_string(),
            open_ports,
            scan_time_ms: rng.gen_range(50..=5000),
        }
    }

    /// Look up MAC address vendor (simulated OUI database).
    pub fn mac_lookup(&self, mac: &str) -> MacLookupResult {
        let mac_upper = mac.to_uppercase();
        let prefix = mac_upper
            .chars()
            .take(8)
            .collect::<String>()
            .replace(':', "");

        let vendor_info = match prefix.as_str().chars().take(6).collect::<String>().as_str() {
            "AABBCC" => ("Cisco Systems, Inc.", "San Jose, CA"),
            "001122" => ("Intel Corporation", "Santa Clara, CA"),
            "0050BA" => ("D-Link Corporation", "Taipei, Taiwan"),
            "080027" => ("PCS Systemtechnik GmbH", "Munich, Germany"),
            "3C5EC4" => ("Huawei Technologies Co., Ltd.", "Shenzhen, China"),
            _ => ("Unknown Vendor", "Unknown"),
        };

        MacLookupResult {
            mac: mac.to_string(),
            vendor: vendor_info.0.to_string(),
            vendor_details: format!("{} - {}", vendor_info.0, vendor_info.1),
        }
    }

    /// Log a diagnostic result to the database.
    pub fn log_result(pool: &DbPool, tool_type: &str, target: &str, result: &serde_json::Value) {
        let conn = pool.lock().unwrap();
        let _ = conn.execute(
            "INSERT INTO diag_tools_log (tool_type, target, result) VALUES (?1, ?2, ?3)",
            rusqlite::params![tool_type, target, result.to_string()],
        );
    }
}
