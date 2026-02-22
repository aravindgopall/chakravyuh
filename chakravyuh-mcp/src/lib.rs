//! Chakravyuh MCP (Model Context Protocol) Server
//!
//! This module provides MCP integration for Claude Desktop and other MCP clients.
//! It wraps the HTTP API and exposes Chakravyuh operations as MCP tools.

pub mod mcp_server;
pub mod tools;

pub use mcp_server::McpServer;
pub use tools::Tool;

use anyhow::Result;
use chakravyuh_client::ClientConfig;
use std::net::SocketAddr;

/// MCP Server configuration
#[derive(Debug, Clone)]
pub struct McpConfig {
    /// Host to bind the MCP server to
    pub host: String,
    /// Port to bind the MCP server to
    pub port: u16,
    /// Chakravyuh daemon host
    pub daemon_host: String,
    /// Chakravyuh daemon port
    pub daemon_port: u16,
    /// Name of the MCP server
    pub name: String,
    /// Version of the MCP server
    pub version: String,
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 3000,
            daemon_host: "127.0.0.1".to_string(),
            daemon_port: 9090,
            name: "chakravyuh".to_string(),
            version: "0.1.0".to_string(),
        }
    }
}

impl McpConfig {
    /// Create a new MCP configuration
    pub fn new(host: impl Into<String>, port: u16) -> Self {
        Self {
            host: host.into(),
            port,
            ..Default::default()
        }
    }

    /// Set daemon host
    pub fn with_daemon_host(mut self, host: impl Into<String>) -> Self {
        self.daemon_host = host.into();
        self
    }

    /// Set daemon port
    pub fn with_daemon_port(mut self, port: u16) -> Self {
        self.daemon_port = port;
        self
    }

    /// Get socket address for binding
    pub fn socket_addr(&self) -> Result<SocketAddr> {
        format!("{}:{}", self.host, self.port)
            .parse()
            .map_err(|_| anyhow::anyhow!("Invalid socket address"))
    }

    /// Get client configuration for daemon
    pub fn daemon_client_config(&self) -> ClientConfig {
        ClientConfig::new(&self.daemon_host, self.daemon_port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mcp_config_default() {
        let config = McpConfig::default();
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 3000);
        assert_eq!(config.daemon_host, "127.0.0.1");
        assert_eq!(config.daemon_port, 9090);
    }

    #[test]
    fn test_mcp_config_new() {
        let config = McpConfig::new("localhost", 8000);
        assert_eq!(config.host, "localhost");
        assert_eq!(config.port, 8000);
    }

    #[test]
    fn test_mcp_config_with_daemon_host() {
        let config = McpConfig::default()
            .with_daemon_host("example.com");
        assert_eq!(config.daemon_host, "example.com");
    }

    #[test]
    fn test_mcp_config_with_daemon_port() {
        let config = McpConfig::default()
            .with_daemon_port(8080);
        assert_eq!(config.daemon_port, 8080);
    }

    #[test]
    fn test_mcp_config_socket_addr() {
        let config = McpConfig::new("127.0.0.1", 3000);
        let addr = config.socket_addr().expect("Invalid socket address");
        assert_eq!(addr.to_string(), "127.0.0.1:3000");
    }

    #[test]
    fn test_mcp_config_daemon_client_config() {
        let config = McpConfig::default()
            .with_daemon_host("daemon.local")
            .with_daemon_port(8080);
        
        let client_config = config.daemon_client_config();
        assert_eq!(client_config.host, "daemon.local");
        assert_eq!(client_config.port, 8080);
    }
}
