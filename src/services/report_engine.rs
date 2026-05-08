use crate::db::DbPool;
use crate::models::report::{ContentBlock, GeneratedReport, ReportTemplate};
use chrono::Utc;
use tracing::{error, info};

/// Automated report engine that queries SQL data sources and renders HTML templates.
pub struct ReportEngine;

impl ReportEngine {
    pub fn new() -> Self {
        Self
    }

    /// Generate a report from a template, executing SQL data sources.
    pub fn generate_report(
        &self,
        pool: &DbPool,
        template: &ReportTemplate,
        _parameters: Option<&serde_json::Value>,
    ) -> Result<GeneratedReport, String> {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        info!("Generating report: {}", template.name);

        // Execute data sources (SQL queries)
        let content_blocks = self.execute_data_sources(pool, &template.data_sources)?;

        // Render the HTML template with content blocks
        let html = self.render_html(&template.template_html, &content_blocks);

        // Log to diag_tools_log as a report entry
        let conn = pool.lock().unwrap();
        let report_result = serde_json::json!({
            "template_id": template.id,
            "template_name": template.name,
            "blocks_count": content_blocks.len(),
            "generated_at": now,
        });
        let _ = conn.execute(
            "INSERT INTO diag_tools_log (tool_type, target, result, executed_at)
             VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params!["report", template.name, report_result.to_string(), now],
        );
        // Get the inserted id
        let report_id = conn.last_insert_rowid();
        drop(conn);

        Ok(GeneratedReport {
            id: report_id,
            template_name: template.name.clone(),
            html,
            generated_at: now,
        })
    }

    /// Execute all SQL data sources defined in the template.
    fn execute_data_sources(
        &self,
        pool: &DbPool,
        data_sources: &serde_json::Value,
    ) -> Result<Vec<ContentBlock>, String> {
        let sources = match data_sources {
            serde_json::Value::Array(arr) => arr.clone(),
            _ => return Ok(Vec::new()),
        };

        let conn = pool.lock().unwrap();
        let mut blocks = Vec::new();

        for source in sources {
            let source_type = source
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("sql");

            let title = source
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("Untitled")
                .to_string();

            match source_type {
                "sql" => {
                    let query = source
                        .get("query")
                        .and_then(|v| v.as_str())
                        .unwrap_or("SELECT 1");
                    match conn.prepare(query) {
                        Ok(mut stmt) => {
                            let rows: Vec<serde_json::Value> = stmt
                                .query_map([], |row| {
                                    // Build a JSON object from all columns
                                    let mut map = serde_json::Map::new();
                                    for i in 0.. {
                                        match row.get::<_, String>(i) {
                                            Ok(val) => {
                                                map.insert(
                                                    format!("col_{}", i),
                                                    serde_json::Value::String(val),
                                                );
                                            }
                                            Err(_) => break,
                                        }
                                    }
                                    Ok(serde_json::Value::Object(map))
                                })
                                .unwrap()
                                .filter_map(|r| r.ok())
                                .collect();

                            let json_output = serde_json::to_string_pretty(&rows)
                                .unwrap_or_else(|_| "[]".to_string());

                            blocks.push(ContentBlock {
                                block_type: "table".to_string(),
                                title,
                                content: json_output,
                                chart_data: None,
                            });
                        }
                        Err(e) => {
                            error!("Failed to execute SQL query: {}", e);
                            blocks.push(ContentBlock {
                                block_type: "error".to_string(),
                                title,
                                content: format!("Query error: {}", e),
                                chart_data: None,
                            });
                        }
                    }
                }
                "static" => {
                    let content = source
                        .get("content")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    blocks.push(ContentBlock {
                        block_type: "text".to_string(),
                        title,
                        content,
                        chart_data: None,
                    });
                }
                other => {
                    blocks.push(ContentBlock {
                        block_type: "unknown".to_string(),
                        title,
                        content: format!("Unsupported data source type: {}", other),
                        chart_data: None,
                    });
                }
            }
        }

        Ok(blocks)
    }

    /// Render HTML by replacing template blocks with content.
    fn render_html(&self, template_html: &str, blocks: &[ContentBlock]) -> String {
        let mut html = template_html.to_string();

        // Simple block replacement: {{block_N}} -> block content
        for (i, block) in blocks.iter().enumerate() {
            let placeholder = format!("{{{{block_{}}}}}", i);
            let replacement = format!(
                "<div class=\"report-block block-{}\">\n<h3>{}</h3>\n<pre>{}</pre>\n</div>",
                block.block_type, block.title, block.content
            );
            html = html.replace(&placeholder, &replacement);
        }

        // Replace {{content}} with all blocks' content
        if html.contains("{{content}}") {
            let all_content: String = blocks
                .iter()
                .map(|b| {
                    format!(
                        "<div class=\"block block-{}\"><h3>{}</h3><pre>{}</pre></div>",
                        b.block_type, b.title, b.content
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");

            html = html.replace("{{content}}", &all_content);
        }

        // Wrap in full HTML if not already
        if !html.trim().starts_with("<!DOCTYPE") && !html.trim().starts_with("<html") {
            html = format!(
                r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Report</title>
<style>body{{font-family:Arial,sans-serif;margin:20px}}h3{{color:#333}}pre{{background:#f5f5f5;padding:10px;border-radius:4px;overflow-x:auto}}.block{{margin-bottom:20px}}</style>
</head>
<body>{}</body>
</html>"#,
                html
            );
        }

        html
    }
}
