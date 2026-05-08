use crate::database::Database;
use crate::models::{KnowledgeDoc, KnowledgeIngestRequest, RagQuery, RagResult, KnowledgeStats, CategoryCount};
use sha2::{Sha256, Digest};
use uuid::Uuid;
use std::time::Instant;

#[derive(Clone)]
pub struct RagEngine {
    db: Database,
}

impl RagEngine {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn ingest(&self, req: KnowledgeIngestRequest) -> Result<KnowledgeDoc, String> {
        let id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        let tags = req.tags.unwrap_or_default();

        let doc = KnowledgeDoc {
            id: id.clone(),
            title: req.title,
            content: req.content,
            category: req.category,
            tags: tags.clone(),
            created_at: now.clone(),
            updated_at: now,
        };

        let conn = self.db.lock();
        let tags_json = serde_json::to_string(&doc.tags).unwrap_or_default();
        conn.execute(
            "INSERT INTO knowledge_base (id, title, content, category, tags) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![doc.id, doc.title, doc.content, doc.category, tags_json],
        )
        .map_err(|e| e.to_string())?;

        Ok(doc)
    }

    pub async fn query(&self, req: RagQuery) -> RagResult {
        let start = Instant::now();
        let top_k = req.top_k.unwrap_or(5);

        // Retrieve relevant documents
        let docs = self.search_docs(&req.query, &req.category_filter, top_k);
        let confidence = if docs.is_empty() { 0.0 } else { 0.75 };

        // Generate answer based on retrieved docs
        let answer = if docs.is_empty() {
            "No relevant knowledge base articles found for your query. Consider adding more documentation or rephrasing your query.".into()
        } else {
            let sources_summary: Vec<String> = docs.iter()
                .map(|d| format!("[{}] {}", d.title, &d.content[..d.content.len().min(120)]))
                .collect();
            format!(
                "Based on {} relevant document(s) in the knowledge base:\n\n{}\n\nSynthesized answer: The issue described matches patterns found in the knowledge base. Consider applying the documented solutions.",
                docs.len(),
                sources_summary.join("\n")
            )
        };

        RagResult {
            query: req.query,
            answer,
            sources: docs,
            confidence,
        }
    }

    pub async fn search(&self, query: Option<&str>, category: Option<&str>, tags: Option<&[String]>) -> Vec<KnowledgeDoc> {
        let conn = self.db.lock();
        let mut sql = "SELECT id, title, content, category, tags, created_at, updated_at FROM knowledge_base WHERE 1=1".to_string();
        let mut params_vec: Vec<String> = Vec::new();

        if let Some(q) = query {
            if !q.is_empty() {
                params_vec.push(format!("%{}%", q));
                sql.push_str(&format!(" AND (title LIKE ?{} OR content LIKE ?{})", params_vec.len(), params_vec.len() + 1));
                params_vec.push(format!("%{}%", q));
            }
        }
        if let Some(cat) = category {
            if !cat.is_empty() {
                params_vec.push(cat.to_string());
                sql.push_str(&format!(" AND category = ?{}", params_vec.len()));
            }
        }

        sql.push_str(" ORDER BY updated_at DESC LIMIT 50");

        let mut stmt = conn.prepare(&sql).unwrap();
        let params_refs: Vec<&dyn rusqlite::types::ToSql> = params_vec.iter().map(|s| s as &dyn rusqlite::types::ToSql).collect();
        let docs = stmt.query_map(params_refs.as_slice(), |row| {
                Ok(KnowledgeDoc {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    content: row.get(2)?,
                    category: row.get(3)?,
                    tags: {
                        let tags_str: String = row.get(4)?;
                        serde_json::from_str(&tags_str).unwrap_or_default()
                    },
                    created_at: row.get(5)?,
                    updated_at: row.get(6)?,
                })
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();
        docs
    }

    pub async fn stats(&self) -> KnowledgeStats {
        let conn = self.db.lock();
        let total: usize = conn
            .query_row("SELECT COUNT(*) FROM knowledge_base", [], |row| row.get(0))
            .unwrap_or(0);

        let mut stmt = conn
            .prepare("SELECT category, COUNT(*) as cnt FROM knowledge_base GROUP BY category ORDER BY cnt DESC")
            .unwrap();
        let categories: Vec<CategoryCount> = stmt
            .query_map([], |row| {
                Ok(CategoryCount {
                    category: row.get(0)?,
                    count: row.get(1)?,
                })
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();

        KnowledgeStats { total_docs: total, categories }
    }

    pub async fn delete(&self, id: &str) -> Result<bool, String> {
        let conn = self.db.lock();
        let affected = conn
            .execute("DELETE FROM knowledge_base WHERE id = ?1", [id])
            .map_err(|e| e.to_string())?;
        Ok(affected > 0)
    }

    fn search_docs(&self, query: &str, category_filter: &Option<String>, top_k: usize) -> Vec<KnowledgeDoc> {
        let conn = self.db.lock();
        let like_query = format!("%{}%", query);

        let (sql, params_buf): (String, Vec<Box<dyn rusqlite::types::ToSql>>) = if let Some(cat) = category_filter {
            (
                "SELECT id, title, content, category, tags, created_at, updated_at FROM knowledge_base \
                 WHERE (title LIKE ?1 OR content LIKE ?2) AND category = ?3 ORDER BY updated_at DESC LIMIT ?4".into(),
                vec![Box::new(like_query.clone()), Box::new(like_query), Box::new(cat.clone()), Box::new(top_k as i64)],
            )
        } else {
            (
                "SELECT id, title, content, category, tags, created_at, updated_at FROM knowledge_base \
                 WHERE title LIKE ?1 OR content LIKE ?2 ORDER BY updated_at DESC LIMIT ?3".into(),
                vec![Box::new(like_query.clone()), Box::new(like_query), Box::new(top_k as i64)],
            )
        };

        let mut stmt = conn.prepare(&sql).unwrap();
        let param_refs: Vec<&dyn rusqlite::types::ToSql> = params_buf.iter().map(|p| p.as_ref()).collect();
        let docs: Vec<KnowledgeDoc> = stmt
            .query_map(param_refs.as_slice(), |row| {
                Ok(KnowledgeDoc {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    content: row.get(2)?,
                    category: row.get(3)?,
                    tags: {
                        let tags_str: String = row.get(4)?;
                        serde_json::from_str(&tags_str).unwrap_or_default()
                    },
                    created_at: row.get(5)?,
                    updated_at: row.get(6)?,
                })
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();

        docs
    }
}
