use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeDoc {
    pub id: String,
    pub title: String,
    pub content: String,
    pub category: String,
    pub tags: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct KnowledgeIngestRequest {
    pub title: String,
    pub content: String,
    pub category: String,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct RagQuery {
    pub query: String,
    pub top_k: Option<usize>,
    pub category_filter: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RagResult {
    pub query: String,
    pub answer: String,
    pub sources: Vec<KnowledgeDoc>,
    pub confidence: f32,
}

#[derive(Debug, Serialize)]
pub struct KnowledgeStats {
    pub total_docs: usize,
    pub categories: Vec<CategoryCount>,
}

#[derive(Debug, Serialize)]
pub struct CategoryCount {
    pub category: String,
    pub count: usize,
}

#[derive(Debug, Deserialize)]
pub struct KnowledgeSearchRequest {
    pub query: Option<String>,
    pub category: Option<String>,
    pub tags: Option<Vec<String>>,
}
