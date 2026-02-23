use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeadRef {
    pub head: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeEntry {
    pub blob: String, // sha256 hex
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tombstone {
    pub blob: String,
    pub approved: bool,
    pub deleted_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: Uuid,
    pub parent: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub message: String,
    pub tree: HashMap<String, TreeEntry>,
    pub tombstones: HashMap<String, Tombstone>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionRecord {
    pub id: Uuid,
    pub started_at: DateTime<Utc>,
    pub finished_at: DateTime<Utc>,
    pub tool: String,
    pub argv: Vec<String>,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub prev_snapshot: Uuid,
    pub new_snapshot: Uuid,
    pub delta: Option<super::diff::DeltaSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotIndex {
    pub snapshot_id: Uuid,
    pub file_hashes: HashMap<String, String>, // path -> sha256 hash
}