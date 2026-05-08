use axum::{
    extract::{Path, State},
    Json,
};
use crate::models::api::{ApiResponse, EmptyData};
use crate::models::topology::{
    CreateTopologyEdgeRequest, CreateTopologyNodeRequest, TopologyEdge, TopologyGraph,
    TopologyNode,
};
use crate::server::AppState;

pub async fn get_topology_graph(
    State(state): State<AppState>,
) -> Json<ApiResponse<TopologyGraph>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let mut stmt_nodes = match conn.prepare(
        "SELECT id, device_id, label, node_type, x, y, properties, created_at FROM topology_nodes",
    ) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let nodes: Vec<TopologyNode> = match stmt_nodes.query_map([], |row| {
        Ok(TopologyNode {
            id: row.get(0)?,
            device_id: row.get(1)?,
            label: row.get(2)?,
            node_type: row.get(3)?,
            x: row.get(4)?,
            y: row.get(5)?,
            properties: row.get(6)?,
            created_at: row.get(7)?,
        })
    }) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let mut stmt_edges = match conn.prepare(
        "SELECT id, source_node_id, target_node_id, source_port, target_port, edge_type, created_at FROM topology_edges",
    ) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let edges: Vec<TopologyEdge> = match stmt_edges.query_map([], |row| {
        Ok(TopologyEdge {
            id: row.get(0)?,
            source_node_id: row.get(1)?,
            target_node_id: row.get(2)?,
            source_port: row.get(3)?,
            target_port: row.get(4)?,
            edge_type: row.get(5)?,
            created_at: row.get(6)?,
        })
    }) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    Json(ApiResponse::ok(TopologyGraph { nodes, edges }))
}

pub async fn create_topology_node(
    State(state): State<AppState>,
    Json(req): Json<CreateTopologyNodeRequest>,
) -> Json<ApiResponse<TopologyNode>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let x = req.x.unwrap_or(0.0);
    let y = req.y.unwrap_or(0.0);
    let props = req.properties.unwrap_or_else(|| "{}".to_string());

    match conn.execute(
        "INSERT INTO topology_nodes (device_id, label, node_type, x, y, properties)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        rusqlite::params![req.device_id, req.label, req.node_type, x, y, props],
    ) {
        Ok(_) => {}
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let id = conn.last_insert_rowid();

    match conn.query_row(
        "SELECT id, device_id, label, node_type, x, y, properties, created_at
         FROM topology_nodes WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(TopologyNode {
                id: row.get(0)?,
                device_id: row.get(1)?,
                label: row.get(2)?,
                node_type: row.get(3)?,
                x: row.get(4)?,
                y: row.get(5)?,
                properties: row.get(6)?,
                created_at: row.get(7)?,
            })
        },
    ) {
        Ok(node) => Json(ApiResponse::ok_msg("Node created", node)),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}

pub async fn delete_topology_node(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<EmptyData>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };
    match conn.execute("DELETE FROM topology_nodes WHERE id = ?1", rusqlite::params![id]) {
        Ok(n) if n > 0 => Json(ApiResponse::ok_msg("Node deleted", EmptyData)),
        Ok(_) => Json(ApiResponse::not_found("Node not found")),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}

pub async fn create_topology_edge(
    State(state): State<AppState>,
    Json(req): Json<CreateTopologyEdgeRequest>,
) -> Json<ApiResponse<TopologyEdge>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let src_port = req.source_port.unwrap_or_default();
    let tgt_port = req.target_port.unwrap_or_default();
    let edge_type = req.edge_type.unwrap_or_else(|| "link".to_string());

    match conn.execute(
        "INSERT INTO topology_edges (source_node_id, target_node_id, source_port, target_port, edge_type)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![req.source_node_id, req.target_node_id, src_port, tgt_port, edge_type],
    ) {
        Ok(_) => {}
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let id = conn.last_insert_rowid();

    match conn.query_row(
        "SELECT id, source_node_id, target_node_id, source_port, target_port, edge_type, created_at
         FROM topology_edges WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(TopologyEdge {
                id: row.get(0)?,
                source_node_id: row.get(1)?,
                target_node_id: row.get(2)?,
                source_port: row.get(3)?,
                target_port: row.get(4)?,
                edge_type: row.get(5)?,
                created_at: row.get(6)?,
            })
        },
    ) {
        Ok(edge) => Json(ApiResponse::ok_msg("Edge created", edge)),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}

pub async fn delete_topology_edge(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<EmptyData>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };
    match conn.execute("DELETE FROM topology_edges WHERE id = ?1", rusqlite::params![id]) {
        Ok(n) if n > 0 => Json(ApiResponse::ok_msg("Edge deleted", EmptyData)),
        Ok(_) => Json(ApiResponse::not_found("Edge not found")),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}
