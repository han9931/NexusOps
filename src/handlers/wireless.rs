use axum::{
    extract::{Path, Query, State},
    Json,
};
use crate::db::DbPool;
use crate::models::api::ApiResponse;
use crate::models::wireless::{ApDiscoverRequest, SignalHeatmap, WirelessAp, WirelessClient};
use crate::services::wireless_manager::WirelessManager;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct HeatmapQuery {
    pub width: Option<usize>,
    pub height: Option<usize>,
}

pub async fn list_aps(
    State(pool): State<DbPool>,
) -> Json<ApiResponse<Vec<WirelessAp>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, name, model, ip_address, location, status, client_count, channel,
                    tx_power, uptime, last_seen, created_at
             FROM wireless_aps ORDER BY id DESC",
        )
        .unwrap();

    let aps: Vec<WirelessAp> = stmt
        .query_map([], |row| {
            Ok(WirelessAp {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                model: row.get(2)?,
                ip_address: row.get(3)?,
                location: row.get(4)?,
                status: row.get(5)?,
                client_count: row.get(6)?,
                channel: row.get(7)?,
                tx_power: row.get(8)?,
                uptime: row.get(9)?,
                last_seen: row.get(10)?,
                created_at: row.get(11)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(aps))
}

pub async fn get_ap(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<WirelessAp>> {
    let conn = pool.lock().unwrap();
    let result = conn.query_row(
        "SELECT id, name, model, ip_address, location, status, client_count, channel,
                tx_power, uptime, last_seen, created_at
         FROM wireless_aps WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(WirelessAp {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                model: row.get(2)?,
                ip_address: row.get(3)?,
                location: row.get(4)?,
                status: row.get(5)?,
                client_count: row.get(6)?,
                channel: row.get(7)?,
                tx_power: row.get(8)?,
                uptime: row.get(9)?,
                last_seen: row.get(10)?,
                created_at: row.get(11)?,
            })
        },
    );

    match result {
        Ok(ap) => Json(ApiResponse::success(ap)),
        Err(_) => Json(ApiResponse::err(404, "AP not found")),
    }
}

pub async fn create_ap(
    State(pool): State<DbPool>,
    Json(body): Json<WirelessAp>,
) -> Json<ApiResponse<WirelessAp>> {
    let id = {
        let conn = pool.lock().unwrap();
        let result = conn.execute(
            "INSERT INTO wireless_aps (name, model, ip_address, location, status, client_count, channel, tx_power, uptime, last_seen)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            rusqlite::params![
                body.name,
                body.model,
                body.ip_address,
                body.location,
                body.status,
                body.client_count,
                body.channel,
                body.tx_power,
                body.uptime,
                body.last_seen,
            ],
        );

        match result {
            Ok(_) => conn.last_insert_rowid(),
            Err(e) => {
                return Json(ApiResponse::err(500, &format!("Create failed: {}", e)));
            }
        }
    };

    get_ap(State(pool), Path(id)).await
}

pub async fn delete_ap(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<String>> {
    let conn = pool.lock().unwrap();
    // Delete clients first
    let _ = conn.execute("DELETE FROM wireless_clients WHERE ap_id = ?1", rusqlite::params![id]);
    match conn.execute("DELETE FROM wireless_aps WHERE id = ?1", rusqlite::params![id]) {
        Ok(rows) if rows > 0 => Json(ApiResponse::success("AP deleted".to_string())),
        Ok(_) => Json(ApiResponse::err(404, "AP not found")),
        Err(e) => Json(ApiResponse::err(500, &format!("Delete failed: {}", e))),
    }
}

pub async fn list_clients(
    State(pool): State<DbPool>,
) -> Json<ApiResponse<Vec<WirelessClient>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, ap_id, mac_address, ip_address, ssid, signal_strength, connected_at
             FROM wireless_clients ORDER BY id DESC LIMIT 100",
        )
        .unwrap();

    let clients: Vec<WirelessClient> = stmt
        .query_map([], |row| {
            Ok(WirelessClient {
                id: Some(row.get(0)?),
                ap_id: row.get(1)?,
                mac_address: row.get(2)?,
                ip_address: row.get(3)?,
                ssid: row.get(4)?,
                signal_strength: row.get(5)?,
                connected_at: row.get(6)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(clients))
}

pub async fn get_ap_clients(
    State(pool): State<DbPool>,
    Path(ap_id): Path<i64>,
) -> Json<ApiResponse<Vec<WirelessClient>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, ap_id, mac_address, ip_address, ssid, signal_strength, connected_at
             FROM wireless_clients WHERE ap_id = ?1",
        )
        .unwrap();

    let clients: Vec<WirelessClient> = stmt
        .query_map(rusqlite::params![ap_id], |row| {
            Ok(WirelessClient {
                id: Some(row.get(0)?),
                ap_id: row.get(1)?,
                mac_address: row.get(2)?,
                ip_address: row.get(3)?,
                ssid: row.get(4)?,
                signal_strength: row.get(5)?,
                connected_at: row.get(6)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(clients))
}

pub async fn get_heatmap(
    State(pool): State<DbPool>,
    Query(query): Query<HeatmapQuery>,
) -> Json<ApiResponse<SignalHeatmap>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, name, model, ip_address, location, status, client_count, channel, tx_power, uptime, last_seen, created_at FROM wireless_aps")
        .unwrap();

    let aps: Vec<WirelessAp> = stmt
        .query_map([], |row| {
            Ok(WirelessAp {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                model: row.get(2)?,
                ip_address: row.get(3)?,
                location: row.get(4)?,
                status: row.get(5)?,
                client_count: row.get(6)?,
                channel: row.get(7)?,
                tx_power: row.get(8)?,
                uptime: row.get(9)?,
                last_seen: row.get(10)?,
                created_at: row.get(11)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();
    drop(stmt);
    drop(conn);

    let manager = WirelessManager::new();
    let width = query.width.unwrap_or(100);
    let height = query.height.unwrap_or(100);
    let heatmap = manager.generate_heatmap(&aps, width, height);

    Json(ApiResponse::success(heatmap))
}

pub async fn discover_aps(
    State(pool): State<DbPool>,
    Json(body): Json<ApDiscoverRequest>,
) -> Json<ApiResponse<Vec<WirelessAp>>> {
    let manager = WirelessManager::new();
    match manager.discover_aps(&body.subnet) {
        Ok(aps) => {
            WirelessManager::save_aps(&pool, &aps);
            Json(ApiResponse::success(aps))
        }
        Err(e) => Json(ApiResponse::err(500, &format!("Discovery failed: {}", e))),
    }
}
