use axum::{
    extract::{Path, Query, State},
    Json,
};
use crate::models::api::{ApiResponse, PaginatedResponse};
use crate::models::device::{
    CreateDeviceRequest, Device, DeviceFilter, UpdateDeviceRequest,
};
use crate::server::AppState;

// ---- Error codes ----
const NOT_FOUND: i32 = 1001;
const VALIDATION_ERROR: i32 = 1002;

// ---- Helper to map rows ----
fn row_to_device(row: &rusqlite::Row) -> rusqlite::Result<Device> {
    Ok(Device {
        id: row.get("id")?,
        name: row.get("name")?,
        ip_address: row.get("ip_address")?,
        vendor: row.get("vendor")?,
        model: row.get("model")?,
        status: row.get("status")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
    })
}

// ===== LIST =====
/// GET /api/devices?page=1&page_size=10&search=&vendor=&status=
pub async fn list_devices(
    State(state): State<AppState>,
    Query(filter): Query<DeviceFilter>,
) -> Json<ApiResponse<PaginatedResponse<Device>>> {
    let db = state.db.lock().unwrap();

    let page = filter.page.unwrap_or(1).max(1);
    let page_size = filter.page_size.unwrap_or(10).min(100);

    // Build dynamic WHERE clause
    let mut conditions: Vec<String> = vec![];
    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = vec![];

    if let Some(ref search) = filter.search {
        if !search.trim().is_empty() {
            conditions.push(format!(
                "(name LIKE ?{} OR ip_address LIKE ?{} OR vendor LIKE ?{} OR model LIKE ?{})",
                params.len() + 1,
                params.len() + 2,
                params.len() + 3,
                params.len() + 4,
            ));
            let s = format!("%{}%", search.trim());
            params.push(Box::new(s.clone()));
            params.push(Box::new(s.clone()));
            params.push(Box::new(s.clone()));
            params.push(Box::new(s));
        }
    }

    if let Some(ref vendor) = filter.vendor {
        if !vendor.trim().is_empty() {
            conditions.push(format!("vendor = ?{}", params.len() + 1));
            params.push(Box::new(vendor.clone()));
        }
    }

    if let Some(ref status) = filter.status {
        if !status.trim().is_empty() {
            conditions.push(format!("status = ?{}", params.len() + 1));
            params.push(Box::new(status.clone()));
        }
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    // Count total
    let count_sql = format!("SELECT COUNT(*) FROM devices {}", where_clause);
    let total: u64 = {
        let mut stmt = db.prepare(&count_sql).unwrap();
        let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
        stmt.query_row(param_refs.as_slice(), |row| row.get::<_, i64>(0))
            .unwrap_or(0) as u64
    };

    // Fetch page
    let offset = ((page - 1) * page_size) as i64;
    let limit = page_size as i64;
    let query_sql = format!(
        "SELECT id, name, ip_address, vendor, model, status, created_at, updated_at
         FROM devices {}
         ORDER BY id ASC
         LIMIT ?{} OFFSET ?{}",
        where_clause,
        params.len() + 1,
        params.len() + 2,
    );
    params.push(Box::new(limit));
    params.push(Box::new(offset));

    let mut stmt = db.prepare(&query_sql).unwrap();
    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let items: Vec<Device> = stmt
        .query_map(param_refs.as_slice(), |row| row_to_device(row))
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::ok(PaginatedResponse::new(
        items, total, page, page_size,
    )))
}

// ===== GET ONE =====
/// GET /api/devices/:id
pub async fn get_device(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<Device>> {
    let db = state.db.lock().unwrap();

    match db.query_row(
        "SELECT id, name, ip_address, vendor, model, status, created_at, updated_at
         FROM devices WHERE id = ?1",
        [id],
        |row| row_to_device(row),
    ) {
        Ok(device) => Json(ApiResponse::ok(device)),
        Err(_) => Json(ApiResponse::err(NOT_FOUND, format!("Device {} not found", id))),
    }
}

// ===== CREATE =====
/// POST /api/devices
pub async fn create_device(
    State(state): State<AppState>,
    Json(body): Json<CreateDeviceRequest>,
) -> Json<ApiResponse<Device>> {
    // Validate
    if let Some(err) = body.validate() {
        return Json(ApiResponse::err(VALIDATION_ERROR, err));
    }

    let db = state.db.lock().unwrap();

    match db.execute(
        "INSERT INTO devices (name, ip_address, vendor, model, status) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![body.name.trim(), body.ip_address.trim(), body.vendor.trim(), body.model.trim(), body.status],
    ) {
        Ok(_) => {
            let id = db.last_insert_rowid();
            let device = db
                .query_row(
                    "SELECT id, name, ip_address, vendor, model, status, created_at, updated_at
                     FROM devices WHERE id = ?1",
                    [id],
                    |row| row_to_device(row),
                )
                .unwrap();
            Json(ApiResponse::ok(device))
        }
        Err(e) => Json(ApiResponse::err(500, format!("Database error: {}", e))),
    }
}

// ===== UPDATE =====
/// PUT /api/devices/:id
pub async fn update_device(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<UpdateDeviceRequest>,
) -> Json<ApiResponse<Device>> {
    // Validate
    if let Some(err) = body.validate() {
        return Json(ApiResponse::err(VALIDATION_ERROR, err));
    }

    let db = state.db.lock().unwrap();

    // Check existence
    let exists: bool = db
        .query_row(
            "SELECT COUNT(*) > 0 FROM devices WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .unwrap_or(false);

    if !exists {
        return Json(ApiResponse::err(NOT_FOUND, format!("Device {} not found", id)));
    }

    // Build dynamic UPDATE
    let mut sets: Vec<String> = vec![];
    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = vec![];

    if let Some(ref name) = body.name {
        sets.push(format!("name = ?{}", params.len() + 1));
        params.push(Box::new(name.trim().to_string()));
    }
    if let Some(ref ip) = body.ip_address {
        sets.push(format!("ip_address = ?{}", params.len() + 1));
        params.push(Box::new(ip.trim().to_string()));
    }
    if let Some(ref vendor) = body.vendor {
        sets.push(format!("vendor = ?{}", params.len() + 1));
        params.push(Box::new(vendor.trim().to_string()));
    }
    if let Some(ref model) = body.model {
        sets.push(format!("model = ?{}", params.len() + 1));
        params.push(Box::new(model.trim().to_string()));
    }
    if let Some(ref status) = body.status {
        sets.push(format!("status = ?{}", params.len() + 1));
        params.push(Box::new(status.clone()));
    }

    if sets.is_empty() {
        return Json(ApiResponse::err(VALIDATION_ERROR, "No fields to update"));
    }

    sets.push("updated_at = datetime('now')".to_string());

    params.push(Box::new(id));
    let sql = format!(
        "UPDATE devices SET {} WHERE id = ?{}",
        sets.join(", "),
        params.len()
    );

    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    match db.execute(&sql, param_refs.as_slice()) {
        Ok(_) => {
            let device = db
                .query_row(
                    "SELECT id, name, ip_address, vendor, model, status, created_at, updated_at
                     FROM devices WHERE id = ?1",
                    [id],
                    |row| row_to_device(row),
                )
                .unwrap();
            Json(ApiResponse::ok(device))
        }
        Err(e) => Json(ApiResponse::err(500, format!("Database error: {}", e))),
    }
}

// ===== DELETE =====
/// DELETE /api/devices/:id
pub async fn delete_device(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<String>> {
    let db = state.db.lock().unwrap();

    match db.execute("DELETE FROM devices WHERE id = ?1", [id]) {
        Ok(0) => Json(ApiResponse::err(NOT_FOUND, format!("Device {} not found", id))),
        Ok(_) => Json(ApiResponse::ok(format!("Device {} deleted", id))),
        Err(e) => Json(ApiResponse::err(500, format!("Database error: {}", e))),
    }
}
