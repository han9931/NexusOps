use axum::{
    extract::{Path, State},
    Json,
};
use crate::db::DbPool;
use crate::models::api::ApiResponse;
use crate::models::datacenter::{DatacenterRack, DatacenterRoom};
use crate::services::datacenter_service::DatacenterService;

pub async fn list_rooms(
    State(pool): State<DbPool>,
) -> Json<ApiResponse<Vec<DatacenterRoom>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, name, width, depth, height, description, created_at
             FROM datacenter_rooms ORDER BY id DESC",
        )
        .unwrap();

    let rooms: Vec<DatacenterRoom> = stmt
        .query_map([], |row| {
            Ok(DatacenterRoom {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                width: row.get(2)?,
                depth: row.get(3)?,
                height: row.get(4)?,
                description: row.get(5)?,
                created_at: row.get(6)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(rooms))
}

pub async fn get_room(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<DatacenterRoom>> {
    let conn = pool.lock().unwrap();
    let result = conn.query_row(
        "SELECT id, name, width, depth, height, description, created_at
         FROM datacenter_rooms WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(DatacenterRoom {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                width: row.get(2)?,
                depth: row.get(3)?,
                height: row.get(4)?,
                description: row.get(5)?,
                created_at: row.get(6)?,
            })
        },
    );

    match result {
        Ok(r) => Json(ApiResponse::success(r)),
        Err(_) => Json(ApiResponse::err(404, "Datacenter room not found")),
    }
}

pub async fn create_room(
    State(pool): State<DbPool>,
    Json(body): Json<DatacenterRoom>,
) -> Json<ApiResponse<DatacenterRoom>> {
    let id = {
        let conn = pool.lock().unwrap();
        let result = conn.execute(
            "INSERT INTO datacenter_rooms (name, width, depth, height, description)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                body.name,
                body.width,
                body.depth,
                body.height,
                body.description,
            ],
        );

        match result {
            Ok(_) => conn.last_insert_rowid(),
            Err(e) => {
                return Json(ApiResponse::err(500, &format!("Create failed: {}", e)));
            }
        }
    };

    get_room(State(pool), Path(id)).await
}

pub async fn update_room(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
    Json(body): Json<DatacenterRoom>,
) -> Json<ApiResponse<DatacenterRoom>> {
    let rows = {
        let conn = pool.lock().unwrap();
        conn.execute(
            "UPDATE datacenter_rooms SET name=?1, width=?2, depth=?3, height=?4, description=?5
             WHERE id=?6",
            rusqlite::params![
                body.name,
                body.width,
                body.depth,
                body.height,
                body.description,
                id,
            ],
        )
        .unwrap_or(0)
    };

    if rows == 0 {
        return Json(ApiResponse::err(404, "Datacenter room not found"));
    }

    get_room(State(pool), Path(id)).await
}

pub async fn delete_room(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<String>> {
    let conn = pool.lock().unwrap();
    // Delete child racks first
    let _ = conn.execute(
        "DELETE FROM datacenter_racks WHERE room_id = ?1",
        rusqlite::params![id],
    );
    match conn.execute(
        "DELETE FROM datacenter_rooms WHERE id = ?1",
        rusqlite::params![id],
    ) {
        Ok(rows) if rows > 0 => Json(ApiResponse::success("Datacenter room deleted".to_string())),
        Ok(_) => Json(ApiResponse::err(404, "Datacenter room not found")),
        Err(e) => Json(ApiResponse::err(500, &format!("Delete failed: {}", e))),
    }
}

pub async fn list_racks(
    State(pool): State<DbPool>,
    Path(room_id): Path<i64>,
) -> Json<ApiResponse<Vec<DatacenterRack>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, room_id, name, position_x, position_y, position_z, height, device_count, created_at
             FROM datacenter_racks WHERE room_id = ?1 ORDER BY id",
        )
        .unwrap();

    let racks: Vec<DatacenterRack> = stmt
        .query_map(rusqlite::params![room_id], |row| {
            Ok(DatacenterRack {
                id: Some(row.get(0)?),
                room_id: row.get(1)?,
                name: row.get(2)?,
                position_x: row.get(3)?,
                position_y: row.get(4)?,
                position_z: row.get(5)?,
                height: row.get(6)?,
                device_count: row.get(7)?,
                created_at: row.get(8)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(racks))
}

pub async fn create_rack(
    State(pool): State<DbPool>,
    Path(room_id): Path<i64>,
    Json(body): Json<DatacenterRack>,
) -> Json<ApiResponse<DatacenterRack>> {
    let conn = pool.lock().unwrap();
    let result = conn.execute(
        "INSERT INTO datacenter_racks (room_id, name, position_x, position_y, position_z, height, device_count)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![
            room_id,
            body.name,
            body.position_x,
            body.position_y,
            body.position_z,
            body.height,
            body.device_count,
        ],
    );

    match result {
        Ok(_) => {
            let id = conn.last_insert_rowid();
            let rack = conn
                .query_row(
                    "SELECT id, room_id, name, position_x, position_y, position_z, height, device_count, created_at
                     FROM datacenter_racks WHERE id = ?1",
                    rusqlite::params![id],
                    |row| {
                        Ok(DatacenterRack {
                            id: Some(row.get(0)?),
                            room_id: row.get(1)?,
                            name: row.get(2)?,
                            position_x: row.get(3)?,
                            position_y: row.get(4)?,
                            position_z: row.get(5)?,
                            height: row.get(6)?,
                            device_count: row.get(7)?,
                            created_at: row.get(8)?,
                        })
                    },
                )
                .unwrap();
            Json(ApiResponse::success(rack))
        }
        Err(e) => Json(ApiResponse::err(500, &format!("Create failed: {}", e))),
    }
}

pub async fn update_rack(
    State(pool): State<DbPool>,
    Path(rack_id): Path<i64>,
    Json(body): Json<DatacenterRack>,
) -> Json<ApiResponse<DatacenterRack>> {
    let conn = pool.lock().unwrap();
    let rows = conn
        .execute(
            "UPDATE datacenter_racks SET name=?1, position_x=?2, position_y=?3, position_z=?4,
             height=?5, device_count=?6 WHERE id=?7",
            rusqlite::params![
                body.name,
                body.position_x,
                body.position_y,
                body.position_z,
                body.height,
                body.device_count,
                rack_id,
            ],
        )
        .unwrap_or(0);
    drop(conn);

    if rows == 0 {
        return Json(ApiResponse::err(404, "Rack not found"));
    }

    let conn = pool.lock().unwrap();
    let rack = conn
        .query_row(
            "SELECT id, room_id, name, position_x, position_y, position_z, height, device_count, created_at
             FROM datacenter_racks WHERE id = ?1",
            rusqlite::params![rack_id],
            |row| {
                Ok(DatacenterRack {
                    id: Some(row.get(0)?),
                    room_id: row.get(1)?,
                    name: row.get(2)?,
                    position_x: row.get(3)?,
                    position_y: row.get(4)?,
                    position_z: row.get(5)?,
                    height: row.get(6)?,
                    device_count: row.get(7)?,
                    created_at: row.get(8)?,
                })
            },
        )
        .unwrap();
    Json(ApiResponse::success(rack))
}

pub async fn delete_rack(
    State(pool): State<DbPool>,
    Path(rack_id): Path<i64>,
) -> Json<ApiResponse<String>> {
    let conn = pool.lock().unwrap();
    match conn.execute(
        "DELETE FROM datacenter_racks WHERE id = ?1",
        rusqlite::params![rack_id],
    ) {
        Ok(rows) if rows > 0 => Json(ApiResponse::success("Rack deleted".to_string())),
        Ok(_) => Json(ApiResponse::err(404, "Rack not found")),
        Err(e) => Json(ApiResponse::err(500, &format!("Delete failed: {}", e))),
    }
}

pub async fn get_scene(
    State(pool): State<DbPool>,
    Path(room_id): Path<i64>,
) -> Json<ApiResponse<serde_json::Value>> {
    let service = DatacenterService::new();
    match service.generate_scene_json(&pool, room_id) {
        Ok(scene) => Json(ApiResponse::success(scene)),
        Err(e) => Json(ApiResponse::err(500, &format!("Scene generation failed: {}", e))),
    }
}
