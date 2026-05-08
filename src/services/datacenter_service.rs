use crate::db::DbPool;
use crate::models::datacenter::{CameraConfig, DatacenterRack, DatacenterRoom, LightConfig, Scene3D};
use serde_json::json;
use tracing::info;

/// 3D datacenter scene builder service.
/// Generates JSON scene descriptions for 3D visualization.
pub struct DatacenterService;

impl DatacenterService {
    pub fn new() -> Self {
        Self
    }

    /// Build a 3D scene JSON for a given room, including racks.
    pub fn build_scene(
        &self,
        _pool: &DbPool,
        room: &DatacenterRoom,
        racks: &[DatacenterRack],
    ) -> Scene3D {
        info!("Building 3D scene for room: {}", room.name);

        let camera = CameraConfig {
            position: [room.width / 2.0, room.depth * 2.0, room.height * 1.5],
            target: [room.width / 2.0, room.depth / 2.0, room.height / 2.0],
            fov: 60.0,
        };

        let lights = vec![
            LightConfig {
                light_type: "ambient".to_string(),
                position: [0.0, 0.0, room.height],
                intensity: 0.6,
                color: "#ffffff".to_string(),
            },
            LightConfig {
                light_type: "directional".to_string(),
                position: [room.width / 2.0, room.depth, room.height * 2.0],
                intensity: 0.8,
                color: "#ffffff".to_string(),
            },
        ];

        Scene3D {
            room: room.clone(),
            racks: racks.to_vec(),
            camera,
            lights,
        }
    }

    /// Generate the complete 3D scene JSON for API response.
    pub fn generate_scene_json(
        &self,
        pool: &DbPool,
        room_id: i64,
    ) -> Result<serde_json::Value, String> {
        let (room, racks) = {
            let conn = pool.lock().unwrap();

            // Fetch room
            let mut stmt = conn
                .prepare(
                    "SELECT id, name, width, depth, height, description, created_at
                     FROM datacenter_rooms WHERE id = ?1",
                )
                .map_err(|e| format!("DB error: {}", e))?;

            let room = stmt
                .query_row(rusqlite::params![room_id], |row| {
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
                .map_err(|e| format!("Room not found: {}", e))?;
            drop(stmt);

            // Fetch racks for this room
            let mut stmt2 = conn
                .prepare(
                    "SELECT id, room_id, name, position_x, position_y, position_z, height, device_count, created_at
                     FROM datacenter_racks WHERE room_id = ?1",
                )
                .map_err(|e| format!("DB error: {}", e))?;

            let racks: Vec<DatacenterRack> = stmt2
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

            (room, racks)
        };

        let scene = self.build_scene(pool, &room, &racks);

        // Build the full scene JSON
        let scene_json = json!({
            "scene": {
                "id": format!("room-{}", room_id),
                "name": room.name,
                "dimensions": {
                    "width": room.width,
                    "depth": room.depth,
                    "height": room.height
                }
            },
            "camera": {
                "position": scene.camera.position,
                "target": scene.camera.target,
                "fov": scene.camera.fov
            },
            "lights": scene.lights.iter().map(|l| {
                json!({
                    "type": l.light_type,
                    "position": l.position,
                    "intensity": l.intensity,
                    "color": l.color
                })
            }).collect::<Vec<_>>(),
            "objects": {
                "floor": {
                    "type": "plane",
                    "size": [room.width, room.depth],
                    "color": "#2d2d2d"
                },
                "walls": scene.room.description.lines().map(|_| {
                    json!({
                        "type": "box",
                        "position": [0.0, 0.0, room.height / 2.0],
                        "size": [room.width, 0.1, room.height],
                        "color": "#666666"
                    })
                }).collect::<Vec<_>>(),
                "racks": racks.iter().map(|rack| {
                    json!({
                        "type": "rack",
                        "id": rack.id,
                        "name": rack.name,
                        "position": [rack.position_x, rack.position_y, rack.position_z],
                        "size": [0.6, 1.0, rack.height],
                        "color": "#4488cc",
                        "device_count": rack.device_count
                    })
                }).collect::<Vec<_>>()
            }
        });

        Ok(scene_json)
    }
}
