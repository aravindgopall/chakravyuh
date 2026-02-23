//! JSON output structures for CLI

use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};
use uuid::Uuid;
use std::collections::HashMap;

/// JSON output for `chakravyuh run --json`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunOutput {
    pub action_id: Uuid,
    pub prev_snapshot: Uuid,
    pub new_snapshot: Uuid,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub delta: DeltaOutput,
}

/// JSON output for `chakravyuh diff --json`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffOutput {
    pub snapshot: Uuid,
    pub parent: Option<Uuid>,
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub deleted: Vec<String>,
}

/// JSON output for `chakravyuh log --json`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogOutput {
    pub entries: Vec<LogEntry>,
}

/// Single log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: Uuid,
    pub started_at: DateTime<Utc>,
    pub finished_at: DateTime<Utc>,
    pub tool: String,
    pub argv: Vec<String>,
    pub exit_code: Option<i32>,
    pub prev_snapshot: Uuid,
    pub new_snapshot: Uuid,
    pub delta: DeltaOutput,
}

/// JSON output for `chakravyuh status --json`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusOutput {
    pub workspace: String,
    pub store: String,
    pub head: Uuid,
    pub head_message: String,
    pub head_created_at: DateTime<Utc>,
    pub parent: Option<Uuid>,
    pub files: usize,
    pub pending_deletes: usize,
}

/// JSON output for `chakravyuh head`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeadOutput {
    pub head: Uuid,
}

/// JSON output for `chakravyuh show <snapshot>`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShowOutput {
    pub id: Uuid,
    pub parent: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub message: String,
    pub files: usize,
    pub tree: HashMap<String, TreeEntryOutput>,
    pub tombstones: Vec<TombstoneOutput>,
}

/// Tree entry in show output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeEntryOutput {
    pub blob: String,
    pub size: u64,
}

/// Tombstone entry in show output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TombstoneOutput {
    pub path: String,
    pub blob: String,
    pub approved: bool,
    pub deleted_at: DateTime<Utc>,
}

/// JSON output for `chakravyuh pending-deletes`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingDeletesOutput {
    pub pending: Vec<PendingDelete>,
}

/// Single pending delete
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingDelete {
    pub path: String,
    pub blob: String,
    pub deleted_at: DateTime<Utc>,
}

/// Delta summary in JSON output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaOutput {
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub deleted: Vec<String>,
    pub deleted_pending: usize,
}

impl DeltaOutput {
    /// Convert from DeltaSummary
    pub fn from_summary(summary: &crate::store::diff::DeltaSummary) -> Self {
        DeltaOutput {
            added: summary.added.clone(),
            modified: summary.modified.clone(),
            deleted: summary.deleted.clone(),
            deleted_pending: summary.deleted_pending,
        }
    }
}
