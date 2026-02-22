//! MCP Tools definitions and handlers
//!
//! Implements tool schemas and handlers for all Chakravyuh operations.

use chakravyuh_client::{ChakravyuhClient, RunActionRequest};
use serde_json::{json, Value};

/// Tool schema definition
#[derive(Debug, Clone)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

/// Run action tool schema
pub fn run_action_tool_schema() -> Value {
    json!({
        "name": "chakravyuh.run_action",
        "description": "Execute an action in the workspace and create a checkpoint snapshot",
        "inputSchema": {
            "type": "object",
            "properties": {
                "command": {
                    "type": "array",
                    "items": {"type": "string"},
                    "description": "Command and arguments to execute"
                },
                "cpu_percent": {
                    "type": "integer",
                    "description": "CPU limit as percentage (optional, default: unlimited)"
                },
                "mem_mb": {
                    "type": "integer",
                    "description": "Memory limit in MB (optional, default: unlimited)"
                },
                "pids": {
                    "type": "integer",
                    "description": "Process ID limit (optional, default: unlimited)"
                },
                "message": {
                    "type": "string",
                    "description": "Custom message for this action (optional)"
                }
            },
            "required": ["command"]
        }
    })
}

/// Checkout snapshot tool schema
pub fn checkout_snapshot_tool_schema() -> Value {
    json!({
        "name": "chakravyuh.checkout_snapshot",
        "description": "Restore the workspace to a specific snapshot",
        "inputSchema": {
            "type": "object",
            "properties": {
                "snapshot_id": {
                    "type": "string",
                    "description": "ID of the snapshot to restore"
                }
            },
            "required": ["snapshot_id"]
        }
    })
}

/// Diff snapshots tool schema
pub fn diff_snapshots_tool_schema() -> Value {
    json!({
        "name": "chakravyuh.diff_snapshots",
        "description": "Get the diff between two snapshots",
        "inputSchema": {
            "type": "object",
            "properties": {
                "from_id": {
                    "type": "string",
                    "description": "Source snapshot ID (optional, defaults to parent)"
                },
                "to_id": {
                    "type": "string",
                    "description": "Target snapshot ID (optional, defaults to HEAD)"
                }
            }
        }
    })
}

/// List snapshots tool schema
pub fn list_snapshots_tool_schema() -> Value {
    json!({
        "name": "chakravyuh.list_snapshots",
        "description": "List all snapshots in the workspace",
        "inputSchema": {
            "type": "object",
            "properties": {}
        }
    })
}

/// Get status tool schema
pub fn get_status_tool_schema() -> Value {
    json!({
        "name": "chakravyuh.get_status",
        "description": "Get the current status of the daemon",
        "inputSchema": {
            "type": "object",
            "properties": {}
        }
    })
}

/// Call run_action tool
pub async fn call_run_action(client: &ChakravyuhClient, args: Value) -> Value {
    let command = match args.get("command").and_then(|c| c.as_array()) {
        Some(cmd) => cmd
            .iter()
            .filter_map(|v| v.as_str())
            .map(|s| s.to_string())
            .collect(),
        None => return json!({
            "error": "Missing required parameter: command",
            "type": "error"
        }),
    };

    let request = RunActionRequest {
        command,
        cpu_percent: args.get("cpu_percent").and_then(|v| v.as_u64()),
        mem_mb: args.get("mem_mb").and_then(|v| v.as_u64()),
        pids: args.get("pids").and_then(|v| v.as_u64()),
        message: args.get("message").and_then(|v| v.as_str()).map(|s| s.to_string()),
    };

    match client.run_action(request).await {
        Ok(response) => json!({
            "type": "tool_result",
            "content": [{
                "type": "text",
                "text": format!("Action executed: ID={}, Status={}", response.id, response.status)
            }]
        }),
        Err(e) => json!({
            "error": format!("Failed to run action: {}", e),
            "type": "error"
        }),
    }
}

/// Call checkout_snapshot tool
pub async fn call_checkout_snapshot(client: &ChakravyuhClient, args: Value) -> Value {
    let snapshot_id = match args.get("snapshot_id").and_then(|id| id.as_str()) {
        Some(id) => id,
        None => return json!({
            "error": "Missing required parameter: snapshot_id",
            "type": "error"
        }),
    };

    match client.checkout(snapshot_id).await {
        Ok(_) => json!({
            "type": "tool_result",
            "content": [{
                "type": "text",
                "text": format!("Checked out snapshot: {}", snapshot_id)
            }]
        }),
        Err(e) => json!({
            "error": format!("Failed to checkout snapshot: {}", e),
            "type": "error"
        }),
    }
}

/// Call diff_snapshots tool
pub async fn call_diff_snapshots(client: &ChakravyuhClient, args: Value) -> Value {
    let from_id = args.get("from_id").and_then(|id| id.as_str());
    let to_id = args.get("to_id").and_then(|id| id.as_str());

    match client.diff(from_id, to_id).await {
        Ok(diff) => json!({
            "type": "tool_result",
            "content": [{
                "type": "text",
                "text": format!(
                    "Diff Summary:\n  Added: {}\n  Modified: {}\n  Deleted: {}\n  Size delta: {} bytes",
                    diff.added_files, diff.modified_files, diff.deleted_files, diff.total_size_delta
                )
            }]
        }),
        Err(e) => json!({
            "error": format!("Failed to get diff: {}", e),
            "type": "error"
        }),
    }
}

/// Call list_snapshots tool
pub async fn call_list_snapshots(client: &ChakravyuhClient, _args: Value) -> Value {
    match client.list_snapshots().await {
        Ok(snapshots) => {
            let snapshot_list = snapshots
                .iter()
                .map(|s| {
                    format!(
                        "  - ID: {}\n    Timestamp: {}\n    Message: {}",
                        s.id,
                        s.timestamp,
                        s.message.as_deref().unwrap_or("(none)")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");

            json!({
                "type": "tool_result",
                "content": [{
                    "type": "text",
                    "text": format!("Snapshots:\n{}", snapshot_list)
                }]
            })
        }
        Err(e) => json!({
            "error": format!("Failed to list snapshots: {}", e),
            "type": "error"
        }),
    }
}

/// Call get_status tool
pub async fn call_get_status(client: &ChakravyuhClient, _args: Value) -> Value {
    match client.status().await {
        Ok(status) => json!({
            "type": "tool_result",
            "content": [{
                "type": "text",
                "text": format!(
                    "Daemon Status:\n  Root: {}\n  Status: {}\n  Uptime: {} seconds",
                    status.root,
                    status.status,
                    status.uptime_secs.unwrap_or(0)
                )
            }]
        }),
        Err(e) => json!({
            "error": format!("Failed to get status: {}", e),
            "type": "error"
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run_action_tool_schema() {
        let schema = run_action_tool_schema();
        assert_eq!(schema.get("name").and_then(|v| v.as_str()), Some("chakravyuh.run_action"));
        assert!(schema.get("inputSchema").is_some());
    }

    #[test]
    fn test_checkout_snapshot_tool_schema() {
        let schema = checkout_snapshot_tool_schema();
        assert_eq!(schema.get("name").and_then(|v| v.as_str()), Some("chakravyuh.checkout_snapshot"));
        assert!(schema.get("inputSchema").is_some());
    }

    #[test]
    fn test_diff_snapshots_tool_schema() {
        let schema = diff_snapshots_tool_schema();
        assert_eq!(schema.get("name").and_then(|v| v.as_str()), Some("chakravyuh.diff_snapshots"));
        assert!(schema.get("inputSchema").is_some());
    }

    #[test]
    fn test_list_snapshots_tool_schema() {
        let schema = list_snapshots_tool_schema();
        assert_eq!(schema.get("name").and_then(|v| v.as_str()), Some("chakravyuh.list_snapshots"));
        assert!(schema.get("inputSchema").is_some());
    }

    #[test]
    fn test_get_status_tool_schema() {
        let schema = get_status_tool_schema();
        assert_eq!(schema.get("name").and_then(|v| v.as_str()), Some("chakravyuh.get_status"));
        assert!(schema.get("inputSchema").is_some());
    }

    #[test]
    fn test_all_tool_schemas_have_descriptions() {
        let tools = vec![
            run_action_tool_schema(),
            checkout_snapshot_tool_schema(),
            diff_snapshots_tool_schema(),
            list_snapshots_tool_schema(),
            get_status_tool_schema(),
        ];

        for tool in tools {
            assert!(tool.get("description").and_then(|v| v.as_str()).is_some());
            assert!(tool.get("inputSchema").is_some());
        }
    }
}
