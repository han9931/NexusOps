use axum::{
    routing::{delete, get, post, put},
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;

use crate::db::DbPool;
use crate::handlers;

pub fn create_app(pool: DbPool) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let api_routes = Router::new()
        // Health
        .route("/api/health", get(handlers::health::health_check))
        .route("/api/version", get(handlers::health::version))
        // Templates
        .route("/api/templates", get(handlers::template::list_templates))
        .route("/api/templates", post(handlers::template::create_template))
        .route(
            "/api/templates/:id",
            get(handlers::template::get_template),
        )
        .route(
            "/api/templates/:id",
            put(handlers::template::update_template),
        )
        .route(
            "/api/templates/:id",
            delete(handlers::template::delete_template),
        )
        .route(
            "/api/templates/render",
            post(handlers::template::render_template),
        )
        .route(
            "/api/templates/preview",
            post(handlers::template::preview_template),
        )
        // Scheduler
        .route(
            "/api/scheduler/tasks",
            get(handlers::scheduler::list_tasks),
        )
        .route(
            "/api/scheduler/tasks",
            post(handlers::scheduler::create_task),
        )
        .route(
            "/api/scheduler/tasks/:id",
            get(handlers::scheduler::get_task),
        )
        .route(
            "/api/scheduler/tasks/:id",
            put(handlers::scheduler::update_task),
        )
        .route(
            "/api/scheduler/tasks/:id",
            delete(handlers::scheduler::delete_task),
        )
        .route(
            "/api/scheduler/tasks/:id/trigger",
            post(handlers::scheduler::trigger_task),
        )
        .route(
            "/api/scheduler/status",
            get(handlers::scheduler::scheduler_status),
        )
        // BGP
        .route("/api/bgp/peers", get(handlers::bgp::list_peers))
        .route("/api/bgp/peers", post(handlers::bgp::create_peer))
        .route("/api/bgp/peers/:id", get(handlers::bgp::get_peer))
        .route(
            "/api/bgp/peers/:id",
            delete(handlers::bgp::delete_peer),
        )
        .route("/api/bgp/routes", get(handlers::bgp::list_routes))
        .route(
            "/api/bgp/routes/:peer_id",
            get(handlers::bgp::get_routes_by_peer),
        )
        .route("/api/bgp/collect", post(handlers::bgp::collect_bgp))
        .route("/api/bgp/changes", get(handlers::bgp::get_changes))
        // Wireless
        .route("/api/wireless/aps", get(handlers::wireless::list_aps))
        .route("/api/wireless/aps", post(handlers::wireless::create_ap))
        .route(
            "/api/wireless/aps/:id",
            get(handlers::wireless::get_ap),
        )
        .route(
            "/api/wireless/aps/:id",
            delete(handlers::wireless::delete_ap),
        )
        .route(
            "/api/wireless/clients",
            get(handlers::wireless::list_clients),
        )
        .route(
            "/api/wireless/aps/:ap_id/clients",
            get(handlers::wireless::get_ap_clients),
        )
        .route(
            "/api/wireless/heatmap",
            get(handlers::wireless::get_heatmap),
        )
        .route(
            "/api/wireless/discover",
            post(handlers::wireless::discover_aps),
        )
        // Workflow
        .route(
            "/api/workflows/definitions",
            get(handlers::workflow::list_definitions),
        )
        .route(
            "/api/workflows/definitions",
            post(handlers::workflow::create_definition),
        )
        .route(
            "/api/workflows/definitions/:id",
            get(handlers::workflow::get_definition),
        )
        .route(
            "/api/workflows/definitions/:id",
            put(handlers::workflow::update_definition),
        )
        .route(
            "/api/workflows/definitions/:id",
            delete(handlers::workflow::delete_definition),
        )
        .route(
            "/api/workflows/definitions/:id/run",
            post(handlers::workflow::run_workflow),
        )
        .route(
            "/api/workflows/runs",
            get(handlers::workflow::list_runs),
        )
        .route(
            "/api/workflows/runs/:id",
            get(handlers::workflow::get_run),
        )
        .route(
            "/api/workflows/runs/:id/nodes",
            get(handlers::workflow::get_run_nodes),
        )
        // Reports
        .route(
            "/api/reports/templates",
            get(handlers::report::list_templates),
        )
        .route(
            "/api/reports/templates",
            post(handlers::report::create_template),
        )
        .route(
            "/api/reports/templates/:id",
            get(handlers::report::get_template),
        )
        .route(
            "/api/reports/templates/:id",
            put(handlers::report::update_template),
        )
        .route(
            "/api/reports/templates/:id",
            delete(handlers::report::delete_template),
        )
        .route(
            "/api/reports/generate",
            post(handlers::report::generate_report),
        )
        .route(
            "/api/reports/history",
            get(handlers::report::report_history),
        )
        // Diagnostics
        .route("/api/diag/ping", post(handlers::diag::ping))
        .route("/api/diag/traceroute", post(handlers::diag::traceroute))
        .route("/api/diag/portscan", post(handlers::diag::port_scan))
        .route(
            "/api/diag/mac-lookup/:mac",
            get(handlers::diag::mac_lookup),
        )
        .route("/api/diag/history", get(handlers::diag::diag_history))
        // Datacenter
        .route(
            "/api/datacenter/rooms",
            get(handlers::datacenter::list_rooms),
        )
        .route(
            "/api/datacenter/rooms",
            post(handlers::datacenter::create_room),
        )
        .route(
            "/api/datacenter/rooms/:id",
            get(handlers::datacenter::get_room),
        )
        .route(
            "/api/datacenter/rooms/:id",
            put(handlers::datacenter::update_room),
        )
        .route(
            "/api/datacenter/rooms/:id",
            delete(handlers::datacenter::delete_room),
        )
        .route(
            "/api/datacenter/rooms/:id/racks",
            get(handlers::datacenter::list_racks),
        )
        .route(
            "/api/datacenter/rooms/:id/racks",
            post(handlers::datacenter::create_rack),
        )
        .route(
            "/api/datacenter/racks/:rack_id",
            put(handlers::datacenter::update_rack),
        )
        .route(
            "/api/datacenter/racks/:rack_id",
            delete(handlers::datacenter::delete_rack),
        )
        .route(
            "/api/datacenter/scene/:room_id",
            get(handlers::datacenter::get_scene),
        );

    Router::new()
        .merge(api_routes)
        .layer(cors)
        .fallback_service(ServeDir::new("static"))
        .with_state(pool)
}
