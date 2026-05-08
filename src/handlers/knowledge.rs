use axum::{extract::State, Json, extract::Query};
use crate::server::AppState;
use crate::models::api::*;
use crate::models::knowledge::*;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct SearchParams {
    pub q: Option<String>,
    pub category: Option<String>,
    pub tags: Option<String>,
}

#[derive(Deserialize)]
pub struct IdPath {
    pub id: String,
}

pub async fn ingest_knowledge(
    State(state): State<AppState>,
    Json(req): Json<KnowledgeIngestRequest>,
) -> Json<ApiResponse<KnowledgeDoc>> {
    match state.rag_engine.ingest(req).await {
        Ok(doc) => Json(ApiResponse::ok(doc)),
        Err(e) => Json(ApiResponse::err(CODE_INTERNAL, e)),
    }
}

pub async fn rag_query(
    State(state): State<AppState>,
    Json(req): Json<RagQuery>,
) -> Json<ApiResponse<RagResult>> {
    let result = state.rag_engine.query(req).await;
    Json(ApiResponse::ok(result))
}

pub async fn search_knowledge(
    State(state): State<AppState>,
    Query(params): Query<SearchParams>,
) -> Json<ApiResponse<Vec<KnowledgeDoc>>> {
    let tags: Option<Vec<String>> = params.tags.as_ref().map(|t| {
        t.split(',').map(|s| s.trim().to_string()).collect()
    });
    let docs = state.rag_engine.search(
        params.q.as_deref(),
        params.category.as_deref(),
        tags.as_deref(),
    ).await;
    Json(ApiResponse::ok(docs))
}

pub async fn get_knowledge_stats(
    State(state): State<AppState>,
) -> Json<ApiResponse<KnowledgeStats>> {
    let stats = state.rag_engine.stats().await;
    Json(ApiResponse::ok(stats))
}

pub async fn delete_knowledge(
    State(state): State<AppState>,
    axum::extract::Path(IdPath { id }): axum::extract::Path<IdPath>,
) -> Json<ApiResponse<String>> {
    match state.rag_engine.delete(&id).await {
        Ok(true) => Json(ApiResponse::ok(format!("Document {} deleted", id))),
        Ok(false) => Json(ApiResponse::err(CODE_NOT_FOUND, format!("Document {} not found", id))),
        Err(e) => Json(ApiResponse::err(CODE_INTERNAL, e)),
    }
}
