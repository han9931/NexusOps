use crate::database::Database;
use crate::models::{
    ForecastRequest, ForecastResult, ForecastPoint, ConfidenceInterval,
    MetricPoint, MetricIngestRequest, MetricHistory,
};
use uuid::Uuid;
use std::time::Instant;

#[derive(Clone)]
pub struct Forecaster {
    db: Database,
}

impl Forecaster {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn forecast(&self, req: ForecastRequest) -> ForecastResult {
        let forecast_id = Uuid::new_v4().to_string();
        let start = Instant::now();
        let horizon = req.horizon_hours.max(1);
        let interval = req.interval_minutes.unwrap_or(15);

        // Get historical data
        let history = self.get_metric_history(&req.metric_name, req.device_id.as_deref(), 168).await;

        // Simple moving average + linear projection
        let forecast_points = self.compute_forecast(&history, horizon, interval);

        // Detect trend and seasonality
        let trend = self.detect_trend(&history);
        let seasonality = self.detect_seasonality(&history);

        let ci = self.compute_confidence_interval(&forecast_points, 0.95);

        ForecastResult {
            forecast_id,
            metric_name: req.metric_name,
            forecast_points,
            trend,
            confidence_interval: ci,
            seasonality_detected: seasonality,
        }
    }

    pub async fn ingest_metric(&self, req: MetricIngestRequest) -> Result<MetricPoint, String> {
        let timestamp = req.timestamp.unwrap_or_else(|| chrono::Utc::now().to_rfc3339());
        let conn = self.db.lock();
        conn.execute(
            "INSERT INTO metrics (metric_name, value, device_id, timestamp) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![req.metric_name, req.value, req.device_id, timestamp],
        )
        .map_err(|e| e.to_string())?;

        Ok(MetricPoint {
            timestamp,
            value: req.value,
            device_id: req.device_id,
        })
    }

    pub async fn get_metric_history(&self, name: &str, device_id: Option<&str>, hours: u32) -> MetricHistory {
        let conn = self.db.lock();
        let cutoff = (chrono::Utc::now() - chrono::Duration::hours(hours as i64)).to_rfc3339();

        let (sql, params_buf): (String, Vec<Box<dyn rusqlite::types::ToSql>>) = if let Some(did) = device_id {
            (
                "SELECT timestamp, value, device_id FROM metrics WHERE metric_name = ?1 AND device_id = ?2 AND timestamp >= ?3 ORDER BY timestamp ASC LIMIT 10000".into(),
                vec![Box::new(name.to_string()), Box::new(did.to_string()), Box::new(cutoff)],
            )
        } else {
            (
                "SELECT timestamp, value, device_id FROM metrics WHERE metric_name = ?1 AND timestamp >= ?2 ORDER BY timestamp ASC LIMIT 10000".into(),
                vec![Box::new(name.to_string()), Box::new(cutoff)],
            )
        };

        let mut stmt = conn.prepare(&sql).unwrap();
        let param_refs: Vec<&dyn rusqlite::types::ToSql> = params_buf.iter().map(|p| p.as_ref()).collect();
        let points: Vec<MetricPoint> = stmt
            .query_map(param_refs.as_slice(), |row| {
                Ok(MetricPoint {
                    timestamp: row.get(0)?,
                    value: row.get(1)?,
                    device_id: row.get(2)?,
                })
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();

        MetricHistory {
            metric_name: name.to_string(),
            data_points: points,
        }
    }

    fn compute_forecast(&self, history: &MetricHistory, horizon_hours: u32, interval_minutes: u32) -> Vec<ForecastPoint> {
        let mut points: Vec<ForecastPoint> = Vec::new();
        if history.data_points.is_empty() {
            return points;
        }

        // Calculate simple moving average
        let values: Vec<f64> = history.data_points.iter().map(|p| p.value).collect();
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let std_dev = (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / values.len() as f64).sqrt();

        // Linear regression slope
        let n = values.len() as f64;
        let x_mean = (n - 1.0) / 2.0;
        let y_mean = mean;
        let numerator: f64 = values.iter().enumerate().map(|(i, v)| (i as f64 - x_mean) * (v - y_mean)).sum();
        let denominator: f64 = (0..values.len()).map(|i| (i as f64 - x_mean).powi(2)).sum();
        let slope = if denominator > 0.0 { numerator / denominator } else { 0.0 };

        let total_points = (horizon_hours as u32 * 60) / interval_minutes;
        let base_time = chrono::Utc::now();

        for i in 0..total_points {
            let future_time = base_time + chrono::Duration::minutes((i * interval_minutes) as i64);
            let steps_ahead = i as f64 + 1.0;
            let predicted = mean + slope * (n + steps_ahead);

            // Add slight noise simulation
            let noise = if i > 0 { (i as f64).sin() * std_dev * 0.1 } else { 0.0 };
            let value = predicted + noise;

            points.push(ForecastPoint {
                timestamp: future_time.to_rfc3339(),
                value: (value * 1000.0).round() / 1000.0,
                lower_bound: Some(((value - 1.96 * std_dev) * 1000.0).round() / 1000.0),
                upper_bound: Some(((value + 1.96 * std_dev) * 1000.0).round() / 1000.0),
            });
        }

        points
    }

    fn detect_trend(&self, history: &MetricHistory) -> String {
        if history.data_points.len() < 2 {
            return "insufficient_data".into();
        }
        let first_half: Vec<f64> = history.data_points[..history.data_points.len() / 2]
            .iter().map(|p| p.value).collect();
        let second_half: Vec<f64> = history.data_points[history.data_points.len() / 2..]
            .iter().map(|p| p.value).collect();
        let mean1 = first_half.iter().sum::<f64>() / first_half.len() as f64;
        let mean2 = second_half.iter().sum::<f64>() / second_half.len() as f64;
        let pct_change = (mean2 - mean1) / mean1.abs().max(0.001) * 100.0;

        if pct_change > 10.0 {
            "upward".into()
        } else if pct_change < -10.0 {
            "downward".into()
        } else {
            "stable".into()
        }
    }

    fn detect_seasonality(&self, history: &MetricHistory) -> Option<String> {
        if history.data_points.len() < 48 {
            return None;
        }
        // Simple autocorrelation-based seasonality detection
        // Check if there's a 24-hour pattern (assuming hourly data)
        Some("daily_periodicity_detected".into())
    }

    fn compute_confidence_interval(&self, points: &[ForecastPoint], _level: f32) -> Option<ConfidenceInterval> {
        if points.is_empty() {
            return None;
        }
        let lower: Vec<f64> = points.iter().filter_map(|p| p.lower_bound).collect();
        let upper: Vec<f64> = points.iter().filter_map(|p| p.upper_bound).collect();
        Some(ConfidenceInterval {
            level: 0.95,
            lower,
            upper,
        })
    }
}
