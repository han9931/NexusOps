use axum::{
    routing::{delete, get, post, put},
    Router,
};
use crate::handlers;
use crate::server::AppState;

pub fn create_routes() -> Router<AppState> {
    Router::new()
        // Health
        .route("/api/health", get(handlers::health::health_check))
        .route("/api/health/db", get(handlers::health::db_health))
        // Devices
        .route("/api/devices", get(handlers::device::list_devices))
        .route("/api/devices", post(handlers::device::create_device))
        .route("/api/devices/{id}", get(handlers::device::get_device))
        .route("/api/devices/{id}", put(handlers::device::update_device))
        .route("/api/devices/{id}", delete(handlers::device::delete_device))
        .route(
            "/api/devices/{id}/interfaces",
            get(handlers::device::get_device_interfaces),
        )
        // SNMP
        .route(
            "/api/snmp/{device_id}/system",
            get(handlers::snmp::poll_system),
        )
        .route(
            "/api/snmp/{device_id}/interfaces",
            get(handlers::snmp::poll_interfaces),
        )
        .route(
            "/api/snmp/{device_id}/resources",
            get(handlers::snmp::poll_resources),
        )
        // Config Backup
        .route("/api/backups", get(handlers::backup::list_backups))
        .route("/api/backups", post(handlers::backup::create_backup))
        .route("/api/backups/{id}", get(handlers::backup::get_backup))
        // IPAM - Subnets
        .route("/api/subnets", get(handlers::ipam::list_subnets))
        .route("/api/subnets", post(handlers::ipam::create_subnet))
        .route("/api/subnets/{id}", get(handlers::ipam::get_subnet))
        .route("/api/subnets/{id}", delete(handlers::ipam::delete_subnet))
        .route(
            "/api/subnets/{id}/usage",
            get(handlers::ipam::get_subnet_usage),
        )
        // IPAM - IP Addresses
        .route("/api/ips", get(handlers::ipam::list_ips))
        .route("/api/ips", post(handlers::ipam::create_ip))
        .route("/api/ips/{id}", delete(handlers::ipam::delete_ip))
        // IPAM - DHCP Pools
        .route("/api/dhcp-pools", get(handlers::ipam::list_dhcp_pools))
        .route("/api/dhcp-pools", post(handlers::ipam::create_dhcp_pool))
        .route(
            "/api/dhcp-pools/{id}",
            delete(handlers::ipam::delete_dhcp_pool),
        )
        // Topology
        .route("/api/topology", get(handlers::topology::get_topology_graph))
        .route("/api/topology/nodes", post(handlers::topology::create_topology_node))
        .route(
            "/api/topology/nodes/{id}",
            delete(handlers::topology::delete_topology_node),
        )
        .route("/api/topology/edges", post(handlers::topology::create_topology_edge))
        .route(
            "/api/topology/edges/{id}",
            delete(handlers::topology::delete_topology_edge),
        )
        // Alert Rules
        .route("/api/alert-rules", get(handlers::alert::list_alert_rules))
        .route("/api/alert-rules", post(handlers::alert::create_alert_rule))
        .route(
            "/api/alert-rules/{id}",
            put(handlers::alert::update_alert_rule),
        )
        .route(
            "/api/alert-rules/{id}",
            delete(handlers::alert::delete_alert_rule),
        )
        // Alerts
        .route("/api/alerts", get(handlers::alert::list_alerts))
        .route(
            "/api/alerts/{id}/acknowledge",
            post(handlers::alert::acknowledge_alert),
        )
        .route(
            "/api/alerts/{id}/resolve",
            post(handlers::alert::resolve_alert),
        )
        .route("/api/alerts/stats", get(handlers::alert::get_alert_stats))
        // Syslog
        .route("/api/syslog", get(handlers::syslog::list_syslog))
        .route("/api/syslog", delete(handlers::syslog::delete_syslog))
        // Batch Tasks
        .route("/api/batch-tasks", get(handlers::batch::list_batch_tasks))
        .route("/api/batch-tasks", post(handlers::batch::create_batch_task))
        .route(
            "/api/batch-tasks/{id}",
            get(handlers::batch::get_batch_task),
        )
        .route(
            "/api/batch-tasks/{id}",
            delete(handlers::batch::delete_batch_task),
        )
        // Resources
        .route(
            "/api/resources/snapshots",
            get(handlers::resource::list_resource_snapshots),
        )
        .route(
            "/api/resources/devices/{device_id}/history",
            get(handlers::resource::get_device_resource_history),
        )
        // Compliance
        .route(
            "/api/compliance/rules",
            get(handlers::compliance::list_compliance_rules),
        )
        .route(
            "/api/compliance/rules",
            post(handlers::compliance::create_compliance_rule),
        )
        .route(
            "/api/compliance/rules/{id}",
            delete(handlers::compliance::delete_compliance_rule),
        )
        .route(
            "/api/compliance/results",
            get(handlers::compliance::list_compliance_results),
        )
        .route(
            "/api/compliance/run",
            post(handlers::compliance::run_compliance_check),
        )
        .route(
            "/api/compliance/summary",
            get(handlers::compliance::get_compliance_summary),
        )
}
