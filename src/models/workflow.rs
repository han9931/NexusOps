use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NodeType {
    Script,
    HttpRequest,
    ManualApproval,
    Notification,
    SubWorkflow,
}

impl std::fmt::Display for NodeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NodeType::Script => write!(f, "script"),
            NodeType::HttpRequest => write!(f, "http_request"),
            NodeType::ManualApproval => write!(f, "manual_approval"),
            NodeType::Notification => write!(f, "notification"),
            NodeType::SubWorkflow => write!(f, "sub_workflow"),
        }
    }
}

impl NodeType {
    pub fn from_str(s: &str) -> Self {
        match s {
            "script" => NodeType::Script,
            "http_request" => NodeType::HttpRequest,
            "manual_approval" => NodeType::ManualApproval,
            "notification" => NodeType::Notification,
            "sub_workflow" => NodeType::SubWorkflow,
            _ => NodeType::Script,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DagNode {
    pub id: String,
    pub name: String,
    pub node_type: NodeType,
    pub config: serde_json::Value,
    pub depends_on: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowDefinition {
    pub id: Option<i64>,
    pub name: String,
    pub description: String,
    pub nodes: Vec<DagNode>,
    pub version: String,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRun {
    pub id: Option<i64>,
    pub definition_id: i64,
    pub status: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub triggered_by: String,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowNodeRun {
    pub id: Option<i64>,
    pub run_id: i64,
    pub node_id: String,
    pub node_name: String,
    pub status: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub output: Option<String>,
    pub error_message: Option<String>,
    pub retry_count: i64,
}
