use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigTemplate {
    pub id: Option<i64>,
    pub name: String,
    pub description: String,
    pub template_content: String,
    pub variables: serde_json::Value,
    pub category: String,
    pub version: String,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderContext {
    pub variables: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RenderRequest {
    pub template_id: i64,
    pub variables: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct RenderResult {
    pub rendered: String,
    pub template_name: String,
}
