//! MCP Server implementation
//!
//! Provides a simple MCP server that handles tool calls and resources.

use crate::{McpConfig, tools};
use anyhow::{Context, Result};
use chakravyuh_client::ChakravyuhClient;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

pub struct McpServer {
    config: McpConfig,
    client: ChakravyuhClient,
}

impl McpServer {
    /// Create a new MCP server
    pub fn new(config: McpConfig) -> Self {
        let client = ChakravyuhClient::with_config(config.daemon_client_config());
        Self { config, client }
    }

    /// Start the MCP server
    pub async fn run(&self) -> Result<()> {
        let addr = self.config.socket_addr()?;
        let listener = TcpListener::bind(addr).await
            .context("Failed to bind to socket")?;

        eprintln!("MCP Server listening on {}", addr);

        loop {
            let (socket, _) = listener.accept().await
                .context("Failed to accept connection")?;
            
            let client = self.client.clone();
            let config = self.config.clone();
            
            tokio::spawn(async move {
                if let Err(e) = handle_connection(socket, client, config).await {
                    eprintln!("Connection error: {}", e);
                }
            });
        }
    }

    /// Get list of available tools
    pub fn list_tools(&self) -> Vec<Value> {
        vec![
            tools::run_action_tool_schema(),
            tools::checkout_snapshot_tool_schema(),
            tools::diff_snapshots_tool_schema(),
            tools::list_snapshots_tool_schema(),
            tools::get_status_tool_schema(),
        ]
    }
}

async fn handle_connection(
    mut socket: TcpStream,
    client: ChakravyuhClient,
    config: McpConfig,
) -> Result<()> {
    let (reader, mut writer) = socket.split();
    let mut reader = BufReader::new(reader);
    let mut line = String::new();

    // Read and respond to requests
    while reader.read_line(&mut line).await? > 0 {
        if line.trim().is_empty() {
            line.clear();
            continue;
        }

        let response = match serde_json::from_str::<Value>(&line) {
            Ok(request) => handle_request(request, &client, &config).await,
            Err(e) => json!({
                "error": format!("Invalid JSON: {}", e),
                "type": "error"
            }),
        };

        writer.write_all(response.to_string().as_bytes()).await?;
        writer.write_all(b"\n").await?;
        
        line.clear();
    }

    Ok(())
}

async fn handle_request(
    request: Value,
    client: &ChakravyuhClient,
    config: &McpConfig,
) -> Value {
    let method = request.get("method").and_then(|v| v.as_str()).unwrap_or("");
    
    match method {
        "initialize" => handle_initialize(config),
        "tools/list" => handle_list_tools(config),
        "tools/call" => handle_tool_call(request, client).await,
        "resources/list" => handle_list_resources(),
        "resources/read" => handle_read_resource(request, client).await,
        _ => json!({
            "error": format!("Unknown method: {}", method),
            "type": "error"
        }),
    }
}

fn handle_initialize(config: &McpConfig) -> Value {
    json!({
        "type": "initialize",
        "server": {
            "name": config.name,
            "version": config.version
        },
        "capabilities": {
            "tools": {},
            "resources": {}
        }
    })
}

fn handle_list_tools(config: &McpConfig) -> Value {
    let server = McpServer::new(config.clone());
    json!({
        "type": "tools/list",
        "tools": server.list_tools()
    })
}

async fn handle_tool_call(request: Value, client: &ChakravyuhClient) -> Value {
    let tool_name = request
        .get("params")
        .and_then(|p| p.get("name"))
        .and_then(|n| n.as_str())
        .unwrap_or("");

    let arguments = request
        .get("params")
        .and_then(|p| p.get("arguments"))
        .cloned()
        .unwrap_or(json!({}));

    match tool_name {
        "chakravyuh.run_action" => tools::call_run_action(client, arguments).await,
        "chakravyuh.checkout_snapshot" => tools::call_checkout_snapshot(client, arguments).await,
        "chakravyuh.diff_snapshots" => tools::call_diff_snapshots(client, arguments).await,
        "chakravyuh.list_snapshots" => tools::call_list_snapshots(client, arguments).await,
        "chakravyuh.get_status" => tools::call_get_status(client, arguments).await,
        _ => json!({
            "error": format!("Unknown tool: {}", tool_name),
            "type": "error"
        }),
    }
}

fn handle_list_resources() -> Value {
    json!({
        "type": "resources/list",
        "resources": [
            {
                "uri": "chakravyuh://snapshots",
                "name": "Chakravyuh Snapshots",
                "description": "List of all snapshots in the workspace",
                "mimeType": "application/json"
            }
        ]
    })
}

async fn handle_read_resource(request: Value, client: &ChakravyuhClient) -> Value {
    let uri = request
        .get("params")
        .and_then(|p| p.get("uri"))
        .and_then(|u| u.as_str())
        .unwrap_or("");

    match uri {
        "chakravyuh://snapshots" => {
            match client.list_snapshots().await {
                Ok(snapshots) => json!({
                    "type": "resource/read",
                    "contents": [{
                        "uri": uri,
                        "mimeType": "application/json",
                        "text": serde_json::to_string(&snapshots).unwrap_or_default()
                    }]
                }),
                Err(e) => json!({
                    "error": format!("Failed to read snapshots: {}", e),
                    "type": "error"
                }),
            }
        }
        _ => json!({
            "error": format!("Unknown resource: {}", uri),
            "type": "error"
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mcp_server_creation() {
        let config = McpConfig::default();
        let server = McpServer::new(config);
        assert_eq!(server.config.name, "chakravyuh");
    }

    #[test]
    fn test_list_tools() {
        let config = McpConfig::default();
        let server = McpServer::new(config);
        let tools = server.list_tools();
        
        assert_eq!(tools.len(), 5);
        let tool_names: Vec<String> = tools
            .iter()
            .filter_map(|t| t.get("name").and_then(|n| n.as_str()).map(|s| s.to_string()))
            .collect();
        
        assert!(tool_names.contains(&"chakravyuh.run_action".to_string()));
        assert!(tool_names.contains(&"chakravyuh.checkout_snapshot".to_string()));
        assert!(tool_names.contains(&"chakravyuh.diff_snapshots".to_string()));
        assert!(tool_names.contains(&"chakravyuh.list_snapshots".to_string()));
        assert!(tool_names.contains(&"chakravyuh.get_status".to_string()));
    }

    #[test]
    fn test_handle_initialize() {
        let config = McpConfig::new("localhost", 3000);
        let response = handle_initialize(&config);
        
        assert_eq!(response.get("type").and_then(|v| v.as_str()), Some("initialize"));
        assert_eq!(
            response.get("server").and_then(|s| s.get("name")).and_then(|n| n.as_str()),
            Some("chakravyuh")
        );
    }

    #[test]
    fn test_handle_list_tools() {
        let config = McpConfig::default();
        let response = handle_list_tools(&config);
        
        assert_eq!(response.get("type").and_then(|v| v.as_str()), Some("tools/list"));
        assert!(response.get("tools").is_some());
    }

    #[test]
    fn test_handle_list_resources() {
        let response = handle_list_resources();
        
        assert_eq!(response.get("type").and_then(|v| v.as_str()), Some("resources/list"));
        assert!(response.get("resources").is_some());
    }
}
