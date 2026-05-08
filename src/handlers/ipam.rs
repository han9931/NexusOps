use axum::{
    extract::{Path, Query, State},
    Json,
};
use crate::database::DbPool;
use crate::models::api::{ApiResponse, EmptyData, PaginatedResponse};
use crate::models::ipam::{
    CreateDhcpPoolRequest, CreateIpAddressRequest, CreateSubnetRequest, DhcpPool, IpAddress,
    Subnet, SubnetUsage,
};
use crate::server::AppState;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct IpamPaginationParams {
    page: Option<i64>,
    page_size: Option<i64>,
    subnet_id: Option<i64>,
}

// ── Subnet CRUD ──

pub async fn list_subnets(
    State(state): State<AppState>,
    Query(params): Query<IpamPaginationParams>,
) -> Json<ApiResponse<PaginatedResponse<Subnet>>> {
    let page = params.page.unwrap_or(1).max(1);
    let page_size = params.page_size.unwrap_or(20).max(1).min(100);
    let offset = (page - 1) * page_size;

    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let total: i64 = conn
        .query_row("SELECT COUNT(*) FROM subnets", [], |row| row.get(0))
        .unwrap_or(0);

    let mut stmt = match conn.prepare(
        "SELECT id, name, network, mask, gateway, vlan_id, site, description, created_at
         FROM subnets ORDER BY id LIMIT ?1 OFFSET ?2",
    ) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let subnets: Vec<Subnet> = match stmt.query_map(rusqlite::params![page_size, offset], |row| {
        Ok(Subnet {
            id: row.get(0)?,
            name: row.get(1)?,
            network: row.get(2)?,
            mask: row.get(3)?,
            gateway: row.get(4)?,
            vlan_id: row.get(5)?,
            site: row.get(6)?,
            description: row.get(7)?,
            created_at: row.get(8)?,
        })
    }) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    Json(ApiResponse::ok(PaginatedResponse::new(
        subnets,
        total,
        page,
        page_size,
    )))
}

pub async fn get_subnet(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<Subnet>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    match conn.query_row(
        "SELECT id, name, network, mask, gateway, vlan_id, site, description, created_at
         FROM subnets WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(Subnet {
                id: row.get(0)?,
                name: row.get(1)?,
                network: row.get(2)?,
                mask: row.get(3)?,
                gateway: row.get(4)?,
                vlan_id: row.get(5)?,
                site: row.get(6)?,
                description: row.get(7)?,
                created_at: row.get(8)?,
            })
        },
    ) {
        Ok(s) => Json(ApiResponse::ok(s)),
        Err(_) => Json(ApiResponse::not_found("Subnet not found")),
    }
}

pub async fn create_subnet(
    State(state): State<AppState>,
    Json(req): Json<CreateSubnetRequest>,
) -> Json<ApiResponse<Subnet>> {
    let id = {
        let conn = match state.db.conn_lock() {
            Ok(c) => c,
            Err(e) => return Json(ApiResponse::internal_error(e)),
        };

        let gateway = req.gateway.unwrap_or_default();
        let site = req.site.unwrap_or_default();
        let description = req.description.unwrap_or_default();

        match conn.execute(
            "INSERT INTO subnets (name, network, mask, gateway, vlan_id, site, description)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![req.name, req.network, req.mask, gateway, req.vlan_id, site, description],
        ) {
            Ok(_) => {}
            Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
        };
        conn.last_insert_rowid()
    }; // conn guard dropped

    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    match conn.query_row(
        "SELECT id, name, network, mask, gateway, vlan_id, site, description, created_at
         FROM subnets WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(Subnet {
                id: row.get(0)?,
                name: row.get(1)?,
                network: row.get(2)?,
                mask: row.get(3)?,
                gateway: row.get(4)?,
                vlan_id: row.get(5)?,
                site: row.get(6)?,
                description: row.get(7)?,
                created_at: row.get(8)?,
            })
        },
    ) {
        Ok(s) => Json(ApiResponse::ok_msg("Subnet created", s)),
        Err(e) => Json(ApiResponse::internal_error(format!("Fetch after create: {}", e))),
    }
}

pub async fn delete_subnet(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<EmptyData>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };
    match conn.execute("DELETE FROM subnets WHERE id = ?1", rusqlite::params![id]) {
        Ok(n) if n > 0 => Json(ApiResponse::ok_msg("Subnet deleted", EmptyData)),
        Ok(_) => Json(ApiResponse::not_found("Subnet not found")),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}

pub async fn get_subnet_usage(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<SubnetUsage>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let subnet = match conn.query_row(
        "SELECT id, name, network, mask, gateway, vlan_id, site, description, created_at
         FROM subnets WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(Subnet {
                id: row.get(0)?,
                name: row.get(1)?,
                network: row.get(2)?,
                mask: row.get(3)?,
                gateway: row.get(4)?,
                vlan_id: row.get(5)?,
                site: row.get(6)?,
                description: row.get(7)?,
                created_at: row.get(8)?,
            })
        },
    ) {
        Ok(s) => s,
        Err(_) => return Json(ApiResponse::not_found("Subnet not found")),
    };

    let total_ips: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM ip_addresses WHERE subnet_id = ?1",
            rusqlite::params![id],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let used_ips: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM ip_addresses WHERE subnet_id = ?1 AND status != 'available'",
            rusqlite::params![id],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let utilization = if total_ips > 0 {
        (used_ips as f64 / total_ips as f64) * 100.0
    } else {
        0.0
    };

    Json(ApiResponse::ok(SubnetUsage {
        subnet,
        total_ips,
        used_ips,
        available_ips: total_ips - used_ips,
        utilization_pct: (utilization * 10.0).round() / 10.0,
    }))
}

// ── IP Address CRUD ──

pub async fn list_ips(
    State(state): State<AppState>,
    Query(params): Query<IpamPaginationParams>,
) -> Json<ApiResponse<PaginatedResponse<IpAddress>>> {
    let page = params.page.unwrap_or(1).max(1);
    let page_size = params.page_size.unwrap_or(20).max(1).min(100);
    let offset = (page - 1) * page_size;

    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let (where_clause, total, params_slice): (String, i64, Vec<Box<dyn rusqlite::types::ToSql>>) =
        if let Some(sid) = params.subnet_id {
            (
                "WHERE subnet_id = ?1".to_string(),
                conn.query_row(
                    "SELECT COUNT(*) FROM ip_addresses WHERE subnet_id = ?1",
                    rusqlite::params![sid],
                    |row| row.get(0),
                )
                .unwrap_or(0),
                vec![Box::new(sid) as Box<dyn rusqlite::types::ToSql>],
            )
        } else {
            (
                String::new(),
                conn.query_row("SELECT COUNT(*) FROM ip_addresses", [], |row| row.get(0))
                    .unwrap_or(0),
                vec![],
            )
        };

    let mut all_params: Vec<Box<dyn rusqlite::types::ToSql>> = params_slice;
    all_params.push(Box::new(page_size));
    all_params.push(Box::new(offset));

    let sql = format!(
        "SELECT id, subnet_id, ip, status, mac_address, hostname, assigned_to, description, created_at
         FROM ip_addresses {} ORDER BY id LIMIT ?{} OFFSET ?{}",
        where_clause,
        all_params.len() - 1,
        all_params.len(),
    );

    let mut stmt = match conn.prepare(&sql) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let ips: Vec<IpAddress> = match stmt.query_map(
        rusqlite::params_from_iter(all_params.iter().map(|p| p.as_ref())),
        |row| {
            Ok(IpAddress {
                id: row.get(0)?,
                subnet_id: row.get(1)?,
                ip: row.get(2)?,
                status: row.get(3)?,
                mac_address: row.get(4)?,
                hostname: row.get(5)?,
                assigned_to: row.get(6)?,
                description: row.get(7)?,
                created_at: row.get(8)?,
            })
        },
    ) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    Json(ApiResponse::ok(PaginatedResponse::new(ips, total, page, page_size)))
}

pub async fn create_ip(
    State(state): State<AppState>,
    Json(req): Json<CreateIpAddressRequest>,
) -> Json<ApiResponse<IpAddress>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let status = req.status.unwrap_or_else(|| "available".to_string());
    let mac = req.mac_address.unwrap_or_default();
    let hostname = req.hostname.unwrap_or_default();
    let assigned = req.assigned_to.unwrap_or_default();
    let desc = req.description.unwrap_or_default();

    match conn.execute(
        "INSERT INTO ip_addresses (subnet_id, ip, status, mac_address, hostname, assigned_to, description)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![req.subnet_id, req.ip, status, mac, hostname, assigned, desc],
    ) {
        Ok(_) => {}
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let id = conn.last_insert_rowid();

    match conn.query_row(
        "SELECT id, subnet_id, ip, status, mac_address, hostname, assigned_to, description, created_at
         FROM ip_addresses WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(IpAddress {
                id: row.get(0)?,
                subnet_id: row.get(1)?,
                ip: row.get(2)?,
                status: row.get(3)?,
                mac_address: row.get(4)?,
                hostname: row.get(5)?,
                assigned_to: row.get(6)?,
                description: row.get(7)?,
                created_at: row.get(8)?,
            })
        },
    ) {
        Ok(ip) => Json(ApiResponse::ok_msg("IP address created", ip)),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}

pub async fn delete_ip(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<EmptyData>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };
    match conn.execute(
        "DELETE FROM ip_addresses WHERE id = ?1",
        rusqlite::params![id],
    ) {
        Ok(n) if n > 0 => Json(ApiResponse::ok_msg("IP address deleted", EmptyData)),
        Ok(_) => Json(ApiResponse::not_found("IP address not found")),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}

// ── DHCP Pool CRUD ──

pub async fn list_dhcp_pools(
    State(state): State<AppState>,
    Query(params): Query<IpamPaginationParams>,
) -> Json<ApiResponse<PaginatedResponse<DhcpPool>>> {
    let page = params.page.unwrap_or(1).max(1);
    let page_size = params.page_size.unwrap_or(20).max(1).min(100);
    let offset = (page - 1) * page_size;

    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let total: i64 = conn
        .query_row("SELECT COUNT(*) FROM dhcp_pools", [], |row| row.get(0))
        .unwrap_or(0);

    let mut stmt = match conn.prepare(
        "SELECT id, subnet_id, name, start_ip, end_ip, gateway, dns_servers, lease_time, enabled, created_at
         FROM dhcp_pools ORDER BY id LIMIT ?1 OFFSET ?2",
    ) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let pools: Vec<DhcpPool> = match stmt.query_map(rusqlite::params![page_size, offset], |row| {
        Ok(DhcpPool {
            id: row.get(0)?,
            subnet_id: row.get(1)?,
            name: row.get(2)?,
            start_ip: row.get(3)?,
            end_ip: row.get(4)?,
            gateway: row.get(5)?,
            dns_servers: row.get(6)?,
            lease_time: row.get(7)?,
            enabled: row.get::<_, i64>(8)? != 0,
            created_at: row.get(9)?,
        })
    }) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    Json(ApiResponse::ok(PaginatedResponse::new(
        pools,
        total,
        page,
        page_size,
    )))
}

pub async fn create_dhcp_pool(
    State(state): State<AppState>,
    Json(req): Json<CreateDhcpPoolRequest>,
) -> Json<ApiResponse<DhcpPool>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };

    let gateway = req.gateway.unwrap_or_default();
    let dns = req.dns_servers.unwrap_or_default();
    let lease = req.lease_time.unwrap_or(86400);
    let enabled = req.enabled.unwrap_or(true) as i64;

    match conn.execute(
        "INSERT INTO dhcp_pools (subnet_id, name, start_ip, end_ip, gateway, dns_servers, lease_time, enabled)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![req.subnet_id, req.name, req.start_ip, req.end_ip, gateway, dns, lease, enabled],
    ) {
        Ok(_) => {}
        Err(e) => return Json(ApiResponse::internal_error(format!("{}", e))),
    };

    let id = conn.last_insert_rowid();

    match conn.query_row(
        "SELECT id, subnet_id, name, start_ip, end_ip, gateway, dns_servers, lease_time, enabled, created_at
         FROM dhcp_pools WHERE id = ?1",
        rusqlite::params![id],
        |row| {
            Ok(DhcpPool {
                id: row.get(0)?,
                subnet_id: row.get(1)?,
                name: row.get(2)?,
                start_ip: row.get(3)?,
                end_ip: row.get(4)?,
                gateway: row.get(5)?,
                dns_servers: row.get(6)?,
                lease_time: row.get(7)?,
                enabled: row.get::<_, i64>(8)? != 0,
                created_at: row.get(9)?,
            })
        },
    ) {
        Ok(pool) => Json(ApiResponse::ok_msg("DHCP pool created", pool)),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}

pub async fn delete_dhcp_pool(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResponse<EmptyData>> {
    let conn = match state.db.conn_lock() {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::internal_error(e)),
    };
    match conn.execute("DELETE FROM dhcp_pools WHERE id = ?1", rusqlite::params![id]) {
        Ok(n) if n > 0 => Json(ApiResponse::ok_msg("DHCP pool deleted", EmptyData)),
        Ok(_) => Json(ApiResponse::not_found("DHCP pool not found")),
        Err(e) => Json(ApiResponse::internal_error(format!("{}", e))),
    }
}
