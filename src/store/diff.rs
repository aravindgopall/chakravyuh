use serde::{Deserialize, Serialize};

use super::model::Snapshot;

#[derive(Debug, Clone)]
pub struct Delta {
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub deleted: Vec<String>,
}

pub fn compute_delta(parent: &Snapshot, child: &Snapshot) -> Delta {
    let mut added = Vec::new();
    let mut modified = Vec::new();
    let mut deleted = Vec::new();

    for (p, c) in &child.tree {
        match parent.tree.get(p) {
            None => added.push(p.clone()),
            Some(prev) => {
                if prev.blob != c.blob {
                    modified.push(p.clone());
                }
            }
        }
    }

    for (p, _) in &parent.tree {
        if !child.tree.contains_key(p) {
            deleted.push(p.clone());
        }
    }

    added.sort();
    modified.sort();
    deleted.sort();

    Delta { added, modified, deleted }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaSummary {
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub deleted: Vec<String>,
    pub deleted_pending: usize,
}

impl DeltaSummary {
    pub fn from_delta(delta: &Delta, child: &Snapshot) -> Self {
        let deleted_pending = child.tombstones.values().filter(|t| !t.approved).count();
        Self {
            added: delta.added.clone(),
            modified: delta.modified.clone(),
            deleted: delta.deleted.clone(),
            deleted_pending,
        }
    }
}