use crate::db::DbPool;
use crate::models::bgp::{BgpPeer, BgpRoute, PrefixChange};
use chrono::Utc;
use rand::Rng;
use std::collections::HashMap;
use tracing::{info, warn};

/// BGP route collector supporting multi-vendor parsing (Cisco, Huawei).
/// Uses simulated SNMP/SSH data collection.
pub struct BgpCollector;

impl BgpCollector {
    pub fn new() -> Self {
        Self
    }

    /// Collect BGP peer information from a device.
    pub fn collect_peers(&self, device_id: i64, vendor: &str) -> Result<Vec<BgpPeer>, String> {
        match vendor.to_lowercase().as_str() {
            "cisco" => self.parse_cisco_peers(device_id),
            "huawei" => self.parse_huawei_peers(device_id),
            _ => Err(format!("Unsupported vendor: {}", vendor)),
        }
    }

    /// Collect BGP routes from a peer.
    pub fn collect_routes(
        &self,
        peer_id: i64,
        vendor: &str,
    ) -> Result<Vec<BgpRoute>, String> {
        match vendor.to_lowercase().as_str() {
            "cisco" => self.parse_cisco_routes(peer_id),
            "huawei" => self.parse_huawei_routes(peer_id),
            _ => Err(format!("Unsupported vendor: {}", vendor)),
        }
    }

    /// Detect prefix changes between old and new route sets.
    pub fn detect_changes(
        old_routes: &[BgpRoute],
        new_routes: &[BgpRoute],
    ) -> Vec<PrefixChange> {
        let mut changes = Vec::new();
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        let old_map: HashMap<&str, &BgpRoute> =
            old_routes.iter().map(|r| (r.prefix.as_str(), r)).collect();
        let new_map: HashMap<&str, &BgpRoute> =
            new_routes.iter().map(|r| (r.prefix.as_str(), r)).collect();

        // Check for new and changed prefixes
        for (prefix, new_route) in &new_map {
            match old_map.get(prefix) {
                Some(old_route) => {
                    if old_route.next_hop != new_route.next_hop
                        || old_route.as_path != new_route.as_path
                    {
                        changes.push(PrefixChange {
                            prefix: prefix.to_string(),
                            old_next_hop: old_route.next_hop.clone(),
                            new_next_hop: new_route.next_hop.clone(),
                            change_type: "modified".to_string(),
                            detected_at: now.clone(),
                        });
                    }
                }
                None => {
                    changes.push(PrefixChange {
                        prefix: prefix.to_string(),
                        old_next_hop: String::new(),
                        new_next_hop: new_route.next_hop.clone(),
                        change_type: "added".to_string(),
                        detected_at: now.clone(),
                    });
                }
            }
        }

        // Check for removed prefixes
        for (prefix, old_route) in &old_map {
            if !new_map.contains_key(prefix) {
                changes.push(PrefixChange {
                    prefix: prefix.to_string(),
                    old_next_hop: old_route.next_hop.clone(),
                    new_next_hop: String::new(),
                    change_type: "removed".to_string(),
                    detected_at: now.clone(),
                });
            }
        }

        changes
    }

    fn parse_cisco_peers(&self, device_id: i64) -> Result<Vec<BgpPeer>, String> {
        // Simulated Cisco BGP output via "show bgp summary"
        let mut rng = rand::thread_rng();
        let peer_count = rng.gen_range(1..=5);

        let mut peers = Vec::new();
        for i in 0..peer_count {
            let asn = 65000 + rng.gen_range(1..=100);
            let prefixes = rng.gen_range(100..=2000);
            peers.push(BgpPeer {
                id: None,
                device_id: Some(device_id),
                local_as: 65001,
                remote_as: asn as i64,
                peer_ip: format!("10.0.{}.{}", i + 1, rng.gen_range(1..=254)),
                state: "established".to_string(),
                uptime: Some(format!("{}d", rng.gen_range(1..=365))),
                prefixes_received: prefixes,
                last_update: Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string()),
                vendor: "cisco".to_string(),
                created_at: None,
            });
        }

        info!(
            "Collected {} Cisco BGP peers for device {}",
            peers.len(),
            device_id
        );
        Ok(peers)
    }

    fn parse_huawei_peers(&self, device_id: i64) -> Result<Vec<BgpPeer>, String> {
        // Simulated Huawei BGP output via "display bgp peer"
        let mut rng = rand::thread_rng();
        let peer_count = rng.gen_range(1..=5);

        let mut peers = Vec::new();
        for i in 0..peer_count {
            let asn = 65000 + rng.gen_range(1..=100);
            let prefixes = rng.gen_range(100..=2000);
            peers.push(BgpPeer {
                id: None,
                device_id: Some(device_id),
                local_as: 65001,
                remote_as: asn as i64,
                peer_ip: format!("10.1.{}.{}", i + 1, rng.gen_range(1..=254)),
                state: "established".to_string(),
                uptime: Some(format!("{}d", rng.gen_range(1..=365))),
                prefixes_received: prefixes,
                last_update: Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string()),
                vendor: "huawei".to_string(),
                created_at: None,
            });
        }

        info!(
            "Collected {} Huawei BGP peers for device {}",
            peers.len(),
            device_id
        );
        Ok(peers)
    }

    fn parse_cisco_routes(&self, peer_id: i64) -> Result<Vec<BgpRoute>, String> {
        let mut rng = rand::thread_rng();
        let route_count = rng.gen_range(5..=20);

        let mut routes = Vec::new();
        for _i in 0..route_count {
            let octet1 = rng.gen_range(10..=223);
            let octet2 = rng.gen_range(0..=255);
            routes.push(BgpRoute {
                id: None,
                peer_id,
                prefix: format!("{}.{}.0.0/16", octet1, octet2),
                next_hop: format!("10.0.0.{}", rng.gen_range(1..=254)),
                as_path: format!("65001 65{:03}", rng.gen_range(1..=999)),
                local_pref: 100,
                med: rng.gen_range(0..=50),
                community: String::new(),
                origin: "i".to_string(),
                timestamp: None,
            });
        }

        Ok(routes)
    }

    fn parse_huawei_routes(&self, peer_id: i64) -> Result<Vec<BgpRoute>, String> {
        let mut rng = rand::thread_rng();
        let route_count = rng.gen_range(5..=20);

        let mut routes = Vec::new();
        for _i in 0..route_count {
            let octet1 = rng.gen_range(10..=223);
            let octet2 = rng.gen_range(0..=255);
            routes.push(BgpRoute {
                id: None,
                peer_id,
                prefix: format!("{}.{}.0.0/16", octet1, octet2),
                next_hop: format!("10.1.0.{}", rng.gen_range(1..=254)),
                as_path: format!("65001 65{:03}", rng.gen_range(1..=999)),
                local_pref: 100,
                med: rng.gen_range(0..=50),
                community: String::new(),
                origin: "i".to_string(),
                timestamp: None,
            });
        }

        Ok(routes)
    }

    /// Save collected peers to database.
    pub fn save_peers(pool: &DbPool, peers: &[BgpPeer]) {
        let conn = pool.lock().unwrap();
        for peer in peers {
            let _ = conn.execute(
                "INSERT INTO bgp_peers (device_id, local_as, remote_as, peer_ip, state, uptime, prefixes_received, last_update, vendor)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                rusqlite::params![
                    peer.device_id,
                    peer.local_as,
                    peer.remote_as,
                    peer.peer_ip,
                    peer.state,
                    peer.uptime,
                    peer.prefixes_received,
                    peer.last_update,
                    peer.vendor,
                ],
            );
        }
    }

    /// Save collected routes to database.
    pub fn save_routes(pool: &DbPool, routes: &[BgpRoute]) {
        let conn = pool.lock().unwrap();
        for route in routes {
            let _ = conn.execute(
                "INSERT INTO bgp_routes (peer_id, prefix, next_hop, as_path, local_pref, med, community, origin)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                rusqlite::params![
                    route.peer_id,
                    route.prefix,
                    route.next_hop,
                    route.as_path,
                    route.local_pref,
                    route.med,
                    route.community,
                    route.origin,
                ],
            );
        }
    }
}

/// Background BGP collection loop (runs every 5 minutes).
pub async fn start_bgp_collector(pool: DbPool) {
    info!("BGP collector started (5-minute interval)");
    let collector = BgpCollector::new();

    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(300)).await;

        // Collect from all existing BGP peers
        let conn = pool.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, device_id, vendor FROM bgp_peers WHERE state = 'established'")
            .unwrap();

        let peers_to_collect: Vec<(i64, i64, String)> = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();
        drop(stmt);
        drop(conn);

        for (peer_id, _device_id, vendor) in &peers_to_collect {
            match collector.collect_routes(*peer_id, vendor) {
                Ok(routes) => {
                    BgpCollector::save_routes(&pool, &routes);
                    info!("Collected {} routes from peer {}", routes.len(), peer_id);
                }
                Err(e) => warn!("Failed to collect routes from peer {}: {}", peer_id, e),
            }
        }
    }
}
