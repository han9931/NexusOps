use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigBackup {
    pub id: i64,
    pub device_id: i64,
    pub device_name: String,
    pub config_type: String,
    pub content: String,
    pub hash: String,
    pub version: i64,
    pub backup_date: String,
    pub status: String,
    pub diff_from_prev: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BackupRequest {
    pub device_id: i64,
    pub config_type: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct BackupDiff {
    pub backup_id: i64,
    pub prev_backup_id: i64,
    pub device_name: String,
    pub backup_date: String,
    pub diff: String,
}
