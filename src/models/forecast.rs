use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct ForecastRequest {
    pub metric_name: String,
    pub device_id: Option<String>,
    pub horizon_hours: u32,
    pub interval_minutes: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct ForecastResult {
    pub forecast_id: String,
    pub metric_name: String,
    pub forecast_points: Vec<ForecastPoint>,
    pub trend: String,
    pub confidence_interval: Option<ConfidenceInterval>,
    pub seasonality_detected: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ForecastPoint {
    pub timestamp: String,
    pub value: f64,
    pub lower_bound: Option<f64>,
    pub upper_bound: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct ConfidenceInterval {
    pub level: f32,
    pub lower: Vec<f64>,
    pub upper: Vec<f64>,
}

#[derive(Debug, Serialize)]
pub struct MetricHistory {
    pub metric_name: String,
    pub data_points: Vec<MetricPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricPoint {
    pub timestamp: String,
    pub value: f64,
    pub device_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct MetricIngestRequest {
    pub metric_name: String,
    pub value: f64,
    pub device_id: Option<String>,
    pub timestamp: Option<String>,
}
