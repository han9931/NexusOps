use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct ConfigGenRequest {
    pub device_type: String,
    pub vendor: String,
    pub parameters: serde_json::Value,
    pub template_name: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ConfigGenResult {
    pub config_id: String,
    pub device_type: String,
    pub vendor: String,
    pub generated_config: String,
    pub validation_errors: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ConfigTemplate {
    pub name: String,
    pub vendor: String,
    pub device_type: String,
    pub description: String,
    pub parameters: Vec<TemplateParameter>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TemplateParameter {
    pub name: String,
    pub param_type: String,
    pub required: bool,
    pub default_value: Option<String>,
    pub description: String,
}
