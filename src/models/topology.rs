use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologyNode {
    pub id: i64,
    pub device_id: Option<i64>,
    pub label: String,
    pub node_type: String,
    pub x: f64,
    pub y: f64,
    pub properties: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateTopologyNodeRequest {
    pub device_id: Option<i64>,
    pub label: String,
    pub node_type: String,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub properties: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologyEdge {
    pub id: i64,
    pub source_node_id: i64,
    pub target_node_id: i64,
    pub source_port: String,
    pub target_port: String,
    pub edge_type: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateTopologyEdgeRequest {
    pub source_node_id: i64,
    pub target_node_id: i64,
    pub source_port: Option<String>,
    pub target_port: Option<String>,
    pub edge_type: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TopologyGraph {
    pub nodes: Vec<TopologyNode>,
    pub edges: Vec<TopologyEdge>,
}

/// Full LLDP discovered topology (for topology discovery service)
#[derive(Debug, Clone, Serialize)]
pub struct LldpNeighbor {
    pub local_port: String,
    pub remote_device: String,
    pub remote_port: String,
}
