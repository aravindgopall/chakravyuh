use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

mod http_client;

pub use http_client::ChakravyuhClient;

/// Represents a checkpoint snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub action_id: String,
    pub parent_id: Option<String>,
    pub message: Option<String>,
}

/// Represents an action execution record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionRecord {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub command: String,
    pub exit_code: i32,
    pub snapshot_id: String,
    pub stdout: Option<String>,
    pub stderr: Option<String>,
}

/// Request to run an action
#[derive(Debug, Serialize, Deserialize)]
pub struct RunActionRequest {
    pub command: Vec<String>,
    pub cpu_percent: Option<u64>,
    pub mem_mb: Option<u64>,
    pub pids: Option<u64>,
    pub message: Option<String>,
}

/// Response from running an action
#[derive(Debug, Deserialize)]
pub struct RunActionResponse {
    pub id: String,
    pub snapshot_id: Option<String>,
    pub status: String,
}

/// Status of the daemon
#[derive(Debug, Deserialize)]
pub struct DaemonStatus {
    pub root: String,
    pub status: String,
    pub uptime_secs: Option<u64>,
}

/// Diff between two snapshots
#[derive(Debug, Deserialize)]
pub struct DiffSummary {
    pub added_files: usize,
    pub modified_files: usize,
    pub deleted_files: usize,
    pub total_size_delta: i64,
}

/// Client configuration
#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub host: String,
    pub port: u16,
    pub timeout_secs: u64,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 9090,
            timeout_secs: 30,
        }
    }
}

impl ClientConfig {
    pub fn new(host: impl Into<String>, port: u16) -> Self {
        Self {
            host: host.into(),
            port,
            timeout_secs: 30,
        }
    }

    pub fn with_timeout(mut self, timeout_secs: u64) -> Self {
        self.timeout_secs = timeout_secs;
        self
    }

    pub fn base_url(&self) -> String {
        format!("http://{}:{}", self.host, self.port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_config_default() {
        let config = ClientConfig::default();
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 9090);
        assert_eq!(config.timeout_secs, 30);
    }

    #[test]
    fn test_client_config_new() {
        let config = ClientConfig::new("localhost", 8080);
        assert_eq!(config.host, "localhost");
        assert_eq!(config.port, 8080);
        assert_eq!(config.timeout_secs, 30);
    }

    #[test]
    fn test_client_config_with_timeout() {
        let config = ClientConfig::default().with_timeout(60);
        assert_eq!(config.timeout_secs, 60);
    }

    #[test]
    fn test_client_config_base_url() {
        let config = ClientConfig::new("example.com", 8080);
        assert_eq!(config.base_url(), "http://example.com:8080");
    }

    #[test]
    fn test_client_config_base_url_default() {
        let config = ClientConfig::default();
        assert_eq!(config.base_url(), "http://127.0.0.1:9090");
    }

    #[test]
    fn test_run_action_request_creation() {
        let req = RunActionRequest {
            command: vec!["python".to_string(), "train.py".to_string()],
            cpu_percent: Some(50),
            mem_mb: Some(512),
            pids: None,
            message: Some("Test run".to_string()),
        };

        assert_eq!(req.command.len(), 2);
        assert_eq!(req.command[0], "python");
        assert_eq!(req.cpu_percent, Some(50));
        assert_eq!(req.mem_mb, Some(512));
        assert_eq!(req.message, Some("Test run".to_string()));
    }

    #[test]
    fn test_run_action_request_serialize() {
        let req = RunActionRequest {
            command: vec!["echo".to_string(), "hello".to_string()],
            cpu_percent: Some(25),
            mem_mb: Some(256),
            pids: Some(10),
            message: Some("Echo test".to_string()),
        };

        let json = serde_json::to_string(&req).expect("Failed to serialize");
        assert!(json.contains("echo"));
        assert!(json.contains("hello"));
        assert!(json.contains("25"));
    }

    #[test]
    fn test_snapshot_creation() {
        let snap = Snapshot {
            id: "snap-123".to_string(),
            timestamp: Utc::now(),
            action_id: "action-456".to_string(),
            parent_id: None,
            message: Some("Test snapshot".to_string()),
        };

        assert_eq!(snap.id, "snap-123");
        assert_eq!(snap.action_id, "action-456");
        assert_eq!(snap.message, Some("Test snapshot".to_string()));
    }

    #[test]
    fn test_action_record_creation() {
        let rec = ActionRecord {
            id: "action-123".to_string(),
            timestamp: Utc::now(),
            command: "echo hello".to_string(),
            exit_code: 0,
            snapshot_id: "snap-456".to_string(),
            stdout: Some("hello\n".to_string()),
            stderr: None,
        };

        assert_eq!(rec.id, "action-123");
        assert_eq!(rec.exit_code, 0);
        assert_eq!(rec.stdout, Some("hello\n".to_string()));
    }

    #[test]
    fn test_diff_summary_creation() {
        let diff = DiffSummary {
            added_files: 5,
            modified_files: 3,
            deleted_files: 1,
            total_size_delta: 1024,
        };

        assert_eq!(diff.added_files, 5);
        assert_eq!(diff.modified_files, 3);
        assert_eq!(diff.deleted_files, 1);
        assert_eq!(diff.total_size_delta, 1024);
    }

    #[test]
    fn test_daemon_status_creation() {
        let status = DaemonStatus {
            root: "/workspace".to_string(),
            status: "running".to_string(),
            uptime_secs: Some(3600),
        };

        assert_eq!(status.root, "/workspace");
        assert_eq!(status.status, "running");
        assert_eq!(status.uptime_secs, Some(3600));
    }

    #[test]
    fn test_chakravyuh_client_creation() {
        let _client = ChakravyuhClient::new();
        // Just verify it can be created - actual network tests would require a running daemon
        assert!(true);
    }

    #[test]
    fn test_chakravyuh_client_with_config() {
        let config = ClientConfig::new("localhost", 8080);
        let _client = ChakravyuhClient::with_config(config);
        assert!(true);
    }

    #[test]
    fn test_chakravyuh_client_default() {
        let _client = ChakravyuhClient::default();
        assert!(true);
    }
}

