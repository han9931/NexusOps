use axum::{
    extract::{Path, State},
    Json,
};
use crate::db::DbPool;
use crate::models::api::ApiResponse;
use crate::models::bgp::{BgpCollectRequest, BgpPeer, BgpRoute, PrefixChange};
use crate::services::bgp_collector::BgpCollector;
use serde_json::json;

pub async fn list_peers(
    State(pool): State<DbPool>,
) -> Json<ApiResponse<Vec<BgpPeer>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, device_id, local_as, remote_as, peer_ip, state, uptime,
                    prefixes_received, last_update, vendor, created_at
             FROM bgp_peers ORDER BY id DESC",
        )
        .unwrap();

    let peers: Vec<BgpPeer> = stmt
        .query_map([], |row| {
            Ok(BgpPeer {
                id: Some(row.get(0)?),
                device_id: row.get(1)?,
                local_as: row.get(2)?,
                remote_as: row.get(3)?,
                peer_ip: row.get(4)?,
                state: row.get(5)?,
                uptime: row.get(6)?,
                prefixes_received: row.get(7)?,
                last_update: row.get(8)?,
                vendor: row.get(9)?,
                created_at: row.get(10)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(peers))
}

pub async fn get_peer(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<BgpPeer>> {
    let conn = pool.lock().unwrap();
    let result = conn.query_row(
        "SELECT id, device_id, local_as, remote_as, peer_ip, state, uptime,
                prefixes_received, last_update, vendor, created_at
         FROM bgp_peers WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(BgpPeer {
                id: Some(row.get(0)?),
                device_id: row.get(1)?,
                local_as: row.get(2)?,
                remote_as: row.get(3)?,
                peer_ip: row.get(4)?,
                state: row.get(5)?,
                uptime: row.get(6)?,
                prefixes_received: row.get(7)?,
                last_update: row.get(8)?,
                vendor: row.get(9)?,
                created_at: row.get(10)?,
            })
        },
    );

    match result {
        Ok(p) => Json(ApiResponse::success(p)),
        Err(_) => Json(ApiResponse::err(404, "BGP peer not found")),
    }
}

pub async fn create_peer(
    State(pool): State<DbPool>,
    Json(body): Json<BgpPeer>,
) -> Json<ApiResponse<BgpPeer>> {
    let id = {
        let conn = pool.lock().unwrap();
        let result = conn.execute(
            "INSERT INTO bgp_peers (device_id, local_as, remote_as, peer_ip, state, uptime,
             prefixes_received, last_update, vendor)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            rusqlite::params![
                body.device_id,
                body.local_as,
                body.remote_as,
                body.peer_ip,
                body.state,
                body.uptime,
                body.prefixes_received,
                body.last_update,
                body.vendor,
            ],
        );

        match result {
            Ok(_) => conn.last_insert_rowid(),
            Err(e) => {
                return Json(ApiResponse::err(500, &format!("Create failed: {}", e)));
            }
        }
    };

    get_peer(State(pool), Path(id)).await
}

pub async fn delete_peer(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<String>> {
    let conn = pool.lock().unwrap();
    match conn.execute("DELETE FROM bgp_peers WHERE id = ?1", rusqlite::params![id]) {
        Ok(rows) if rows > 0 => Json(ApiResponse::success("BGP peer deleted".to_string())),
        Ok(_) => Json(ApiResponse::err(404, "BGP peer not found")),
        Err(e) => Json(ApiResponse::err(500, &format!("Delete failed: {}", e))),
    }
}

pub async fn list_routes(
    State(pool): State<DbPool>,
) -> Json<ApiResponse<Vec<BgpRoute>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, peer_id, prefix, next_hop, as_path, local_pref, med, community, origin, timestamp
             FROM bgp_routes ORDER BY id DESC LIMIT 500",
        )
        .unwrap();

    let routes: Vec<BgpRoute> = stmt
        .query_map([], |row| {
            Ok(BgpRoute {
                id: Some(row.get(0)?),
                peer_id: row.get(1)?,
                prefix: row.get(2)?,
                next_hop: row.get(3)?,
                as_path: row.get(4)?,
                local_pref: row.get(5)?,
                med: row.get(6)?,
                community: row.get(7)?,
                origin: row.get(8)?,
                timestamp: row.get(9)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(routes))
}

pub async fn get_routes_by_peer(
    State(pool): State<DbPool>,
    Path(peer_id): Path<i64>,
) -> Json<ApiResponse<Vec<BgpRoute>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, peer_id, prefix, next_hop, as_path, local_pref, med, community, origin, timestamp
             FROM bgp_routes WHERE peer_id = ?1 ORDER BY id DESC LIMIT 200",
        )
        .unwrap();

    let routes: Vec<BgpRoute> = stmt
        .query_map(rusqlite::params![peer_id], |row| {
            Ok(BgpRoute {
                id: Some(row.get(0)?),
                peer_id: row.get(1)?,
                prefix: row.get(2)?,
                next_hop: row.get(3)?,
                as_path: row.get(4)?,
                local_pref: row.get(5)?,
                med: row.get(6)?,
                community: row.get(7)?,
                origin: row.get(8)?,
                timestamp: row.get(9)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(routes))
}

pub async fn collect_bgp(
    State(pool): State<DbPool>,
    Json(body): Json<BgpCollectRequest>,
) -> Json<ApiResponse<serde_json::Value>> {
    let vendor = body.vendor.unwrap_or_else(|| "cisco".to_string());
    let collector = BgpCollector::new();

    match collector.collect_peers(body.device_id, &vendor) {
        Ok(peers) => {
            let count = peers.len();
            BgpCollector::save_peers(&pool, &peers);
            Json(ApiResponse::success(json!({
                "device_id": body.device_id,
                "vendor": vendor,
                "peers_collected": count,
                "status": "completed"
            })))
        }
        Err(e) => Json(ApiResponse::err(500, &format!("Collection failed: {}", e))),
    }
}

pub async fn get_changes(
    State(pool): State<DbPool>,
) -> Json<ApiResponse<Vec<PrefixChange>>> {
    // Simulated change detection — in production this would compare snapshots
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT prefix, next_hop, timestamp FROM bgp_routes ORDER BY timestamp DESC LIMIT 50")
        .unwrap();

    let current: Vec<(String, String, String)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();
    drop(stmt);
    drop(conn);

    // Simulate some changes based on recent routes
    let mut changes = Vec::new();
    let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

    for (i, (prefix, next_hop, _)) in current.iter().take(10).enumerate() {
        if i % 3 == 0 {
            changes.push(PrefixChange {
                prefix: prefix.clone(),
                old_next_hop: next_hop.clone(),
                new_next_hop: format!("10.99.{}.1", i),
                change_type: "modified".to_string(),
                detected_at: now.clone(),
            });
        }
    }

    Json(ApiResponse::success(changes))
}
