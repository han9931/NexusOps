use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatacenterRoom {
    pub id: Option<i64>,
    pub name: String,
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    pub description: String,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatacenterRack {
    pub id: Option<i64>,
    pub room_id: i64,
    pub name: String,
    pub position_x: f64,
    pub position_y: f64,
    pub position_z: f64,
    pub height: f64,
    pub device_count: i64,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene3D {
    pub room: DatacenterRoom,
    pub racks: Vec<DatacenterRack>,
    pub camera: CameraConfig,
    pub lights: Vec<LightConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CameraConfig {
    pub position: [f64; 3],
    pub target: [f64; 3],
    pub fov: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightConfig {
    pub light_type: String,
    pub position: [f64; 3],
    pub intensity: f64,
    pub color: String,
}
