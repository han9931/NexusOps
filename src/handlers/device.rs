use axum::{
    extract::{Path, Query, State},
    Json,
};
use crate::models::api::{ApiResponse, EmptyData, PaginatedResponse};
use crate::models::device::{
    CreateDeviceRequest, Device, DeviceInterface, DeviceWithInterfaces, UpdateDeviceRequest,
};
use crate::server::AppState;
use serde::Deserialize;

macro_rules! mac_update {
    ($opt:expr, $col:expr, $sets:expr, $params:expr, $idx:expr) => {
        if let Some(ref v) = $opt {
            $sets.push(format!("{} = ?{}", $col, *$idx));
            $params.push(Box::new(v.clone()) as Box<dyn rusqlite::types::ToSql>);
            *$idx += 1;
        }
    };
}

#[derive(Deserialize)]
pub struct PaginationParams {
    page: Option<i64>,
    page_size: Option<i64>,
}

pub async fn list_devices(
    State(state): State<AppState>,
    Query(params): Query<PaginationParams>,
) -> Json<ApiResponse<PaginatedResponse<Device>>> {
    let page = params.page.unwrap_or(1).max(1);
    let page_size = params.page_size.unwrap_or(20).max(1).min(100);
    let offset = (page - 1) * page_size;

    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let total: i64 = conn
        .query_row("SELECT COUNT(*) FROM devices", [], |row| row.get(0))
        .unwrap_or(0);

    let mut stmt = match conn.prepare(
        "SELECT id, name, host, device_type, vendor, model, status, location, created_at, updated_at
         FROM devices ORDER BY id LIMIT ?1 OFFSET ?2",
    ) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("Prepare error: {}", e))),
    };

    let devices: Vec<Device> = match stmt.query_map(rusqlite::params![page_size, offset], |row| {
        Ok(Device {
            id: row.get(0)?,
            name: row.get(1)?,
            host: row.get(2)?,
            device_type: row.get(3)?,
            vendor: row.get(4)?,
            model: row.get(5)?,
            status: row.get(6)?,
            location: row.get(7)?,
            created_at: row.get(8)?,
            updated_at: row.get(9)?,
        })
    }) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("Query error: {}", e))),
    };

    Json(ApiResponse::ok(PaginatedResponse::new(
        devices,
        total,
        page,
        page_size,
    )))
}

pub async fn get_device(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<Device>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    match conn.query_row(
        "SELECT id, name, host, device_type, vendor, model, status, location, created_at, updated_at
         FROM devices WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(Device {
                id: row.get(0)?,
                name: row.get(1)?,
                host: row.get(2)?,
                device_type: row.get(3)?,
                vendor: row.get(4)?,
                model: row.get(5)?,
                status: row.get(6)?,
                location: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        },
    ) {
        Ok(d) => Json(ApiResponse::ok(d)),
        Err(_) => Json(ApiResponse::not_found("Device not found")),
    }
}

pub async fn create_device(
    State(state): State<AppState>,
    Json(req): Json<CreateDeviceRequest>,
) -> Json<ApiResponse<Device>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let status = req.status.unwrap_or_else(|| "unknown".to_string());
    let location = req.location.unwrap_or_default();

    match conn.execute(
        "INSERT INTO devices (name, host, device_type, vendor, model, status, location)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![req.name, req.host, req.device_type, req.vendor, req.model, status, location],
    ) {
        Ok(_) => {}
        Err(e) => return Json(ApiResponse::internal_error(format!("Insert error: {}", e))),
    };

    let id = conn.last_insert_rowid();

    match conn.query_row(
        "SELECT id, name, host, device_type, vendor, model, status, location, created_at, updated_at
         FROM devices WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(Device {
                id: row.get(0)?,
                name: row.get(1)?,
                host: row.get(2)?,
                device_type: row.get(3)?,
                vendor: row.get(4)?,
                model: row.get(5)?,
                status: row.get(6)?,
                location: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        },
    ) {
        Ok(d) => Json(ApiResponse::ok_msg("Device created", d)),
        Err(e) => Json(ApiResponse::internal_error(format!("Fetch after create error: {}", e))),
    }
}

pub async fn update_device(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateDeviceRequest>,
) -> Json<ApiResponse<Device>> {
    // Do all DB work within a block so the guard is dropped before next borrow
    {
        let conn = match state.db.conn_lock() {
            Ok(c) => c,
            Err(e) => return Json(ApiResponse::internal_error(e)),
        };

        // Check existence
        let exists: bool = conn
            .query_row(
                "SELECT COUNT(*) > 0 FROM devices WHERE id = ?1",
                rusqlite::params![id],
                |row| row.get(0),
            )
            .unwrap_or(false);

        if !exists {
            return Json(ApiResponse::not_found("Device not found"));
        }

        // Build dynamic update
        let mut sets = Vec::new();
        let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
        let mut idx = 1;

        mac_update!(&req.name, "name", &mut sets, &mut params, &mut idx);
        mac_update!(&req.host, "host", &mut sets, &mut params, &mut idx);
        mac_update!(&req.device_type, "device_type", &mut sets, &mut params, &mut idx);
        mac_update!(&req.vendor, "vendor", &mut sets, &mut params, &mut idx);
        mac_update!(&req.model, "model", &mut sets, &mut params, &mut idx);
        mac_update!(&req.status, "status", &mut sets, &mut params, &mut idx);
        mac_update!(&req.location, "location", &mut sets, &mut params, &mut idx);

        if !sets.is_empty() {
            sets.push("updated_at = datetime('now')".to_string());
            let sql = format!("UPDATE devices SET {} WHERE id = ?{}", sets.join(", "), idx);
            params.push(Box::new(id));

            if let Err(e) = conn.execute(
                &sql,
                rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
            ) {
                return Json(ApiResponse::internal_error(format!("Update error: {}", e)));
            }
        }
    } // conn guard dropped here

    // Guard is dropped by block scope; now query the updated device
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    match conn.query_row(
        "SELECT id, name, host, device_type, vendor, model, status, location, created_at, updated_at
         FROM devices WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(Device {
                id: row.get(0)?,
                name: row.get(1)?,
                host: row.get(2)?,
                device_type: row.get(3)?,
                vendor: row.get(4)?,
                model: row.get(5)?,
                status: row.get(6)?,
                location: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        },
    ) {
        Ok(d) => Json(ApiResponse::ok(d)),
        Err(_) => Json(ApiResponse::not_found("Device not found")),
    }
}


pub async fn delete_device(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<EmptyData>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    match conn.execute("DELETE FROM devices WHERE id = ?1", rusqlite::params![id]) {
        Ok(affected) if affected > 0 => Json(ApiResponse::ok_msg("Device deleted", EmptyData)),
        Ok(_) => Json(ApiResponse::not_found("Device not found")),
        Err(e) => Json(ApiResponse::internal_error(format!("Delete error: {}", e))),
    }
}

pub async fn get_device_interfaces(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<Vec<DeviceInterface>>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let mut stmt = match conn.prepare(
        "SELECT id, device_id, name, if_type, mac_address, status, speed_mbps, ip_address, subnet_mask, created_at
         FROM interfaces WHERE device_id = ?1 ORDER BY name",
    ) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("Prepare error: {}", e))),
    };

    let interfaces: Vec<DeviceInterface> = match stmt.query_map(rusqlite::params![id], |row| {
        Ok(DeviceInterface {
            id: row.get(0)?,
            device_id: row.get(1)?,
            name: row.get(2)?,
            if_type: row.get(3)?,
            mac_address: row.get(4)?,
            status: row.get(5)?,
            speed_mbps: row.get(6)?,
            ip_address: row.get(7)?,
            subnet_mask: row.get(8)?,
            created_at: row.get(9)?,
        })
    }) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("Query error: {}", e))),
    };

    Json(ApiResponse::ok(interfaces))
}
