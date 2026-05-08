use axum::{
    extract::{Path, State},
    Json,
};
use crate::db::DbPool;
use crate::models::api::ApiResponse;
use crate::models::diag::{
    MacLookupResult, PingRequest, PingResult, PortScanRequest, PortScanResult,
    TracerouteRequest, TracerouteResult,
};
use crate::services::diag_tools::DiagTools;

pub async fn ping(
    State(pool): State<DbPool>,
    Json(body): Json<PingRequest>,
) -> Json<ApiResponse<PingResult>> {
    let tools = DiagTools::new();
    let count = body.count.unwrap_or(4);
    let result = tools.ping(&body.target, count);

    // Log the result
    let result_json = serde_json::to_value(&result).unwrap_or_default();
    DiagTools::log_result(&pool, "ping", &body.target, &result_json);

    Json(ApiResponse::success(result))
}

pub async fn traceroute(
    State(pool): State<DbPool>,
    Json(body): Json<TracerouteRequest>,
) -> Json<ApiResponse<TracerouteResult>> {
    let tools = DiagTools::new();
    let max_hops = body.max_hops.unwrap_or(30);
    let result = tools.traceroute(&body.target, max_hops);

    let result_json = serde_json::to_value(&result).unwrap_or_default();
    DiagTools::log_result(&pool, "traceroute", &body.target, &result_json);

    Json(ApiResponse::success(result))
}

pub async fn port_scan(
    State(pool): State<DbPool>,
    Json(body): Json<PortScanRequest>,
) -> Json<ApiResponse<PortScanResult>> {
    let tools = DiagTools::new();
    let port_range = body.port_range.as_deref();
    let result = tools.port_scan(&body.target, port_range);

    let result_json = serde_json::to_value(&result).unwrap_or_default();
    DiagTools::log_result(&pool, "port_scan", &body.target, &result_json);

    Json(ApiResponse::success(result))
}

pub async fn mac_lookup(
    State(pool): State<DbPool>,
    Path(mac): Path<String>,
) -> Json<ApiResponse<MacLookupResult>> {
    let tools = DiagTools::new();
    let result = tools.mac_lookup(&mac);

    let result_json = serde_json::to_value(&result).unwrap_or_default();
    DiagTools::log_result(&pool, "mac_lookup", &mac, &result_json);

    Json(ApiResponse::success(result))
}

pub async fn diag_history(
    State(pool): State<DbPool>,
) -> Json<ApiResponse<Vec<serde_json::Value>>> {
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, tool_type, target, result, executed_at
             FROM diag_tools_log ORDER BY id DESC LIMIT 50",
        )
        .unwrap();

    let history: Vec<serde_json::Value> = stmt
        .query_map([], |row| {
            let result_str: String = row.get(3)?;
            let result_json: serde_json::Value =
                serde_json::from_str(&result_str).unwrap_or_default();
            Ok(serde_json::json!({
                "id": row.get::<_, i64>(0)?,
                "tool_type": row.get::<_, String>(1)?,
                "target": row.get::<_, String>(2)?,
                "result": result_json,
                "executed_at": row.get::<_, String>(4)?
            }))
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    Json(ApiResponse::success(history))
}
