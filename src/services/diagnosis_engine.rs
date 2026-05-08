use crate::database::Database;

#[derive(Clone)]
pub struct DiagnosisEngine {
    db: Database,
}

impl DiagnosisEngine {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn get_recent_diagnoses(&self, limit: usize) -> Vec<String> {
        let conn = self.db.lock();
        let mut stmt = conn
            .prepare("SELECT diagnosis_id FROM diagnoses ORDER BY created_at DESC LIMIT ?1")
            .unwrap();
        let ids: Vec<String> = stmt
            .query_map([limit as i64], |row| row.get(0))
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();
        ids
    }

    pub async fn store_diagnosis(&self, diagnosis_id: &str, root_cause: &str, confidence: f32) {
        let conn = self.db.lock();
        conn.execute(
            "INSERT INTO diagnoses (diagnosis_id, root_cause, confidence) VALUES (?1, ?2, ?3)",
            rusqlite::params![diagnosis_id, root_cause, confidence],
        )
        .ok();
    }
}
