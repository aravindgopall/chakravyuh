use crate::{
    ActionRecord, ClientConfig, DaemonStatus, DiffSummary, RunActionRequest,
    RunActionResponse, Snapshot,
};
use anyhow::{anyhow, Context, Result};
use hyper::body::{Body, to_bytes};
use hyper::Client as HyperClient;
use hyper::{Request, StatusCode, Uri};

/// HTTP client for interacting with chakravyuhd daemon
#[derive(Clone)]
pub struct ChakravyuhClient {
    pub(crate) config: ClientConfig,
    pub(crate) client: HyperClient<hyper::client::HttpConnector>,
}

impl ChakravyuhClient {
    /// Create a new client with default configuration
    pub fn new() -> Self {
        Self::with_config(ClientConfig::default())
    }

    /// Create a new client with custom configuration
    pub fn with_config(config: ClientConfig) -> Self {
        Self {
            config,
            client: HyperClient::new(),
        }
    }

    /// Health check - verify daemon is running
    pub async fn health(&self) -> Result<bool> {
        let url: Uri = format!("{}/health", self.config.base_url()).parse()?;
        let req = Request::get(url).body(Body::empty())?;

        match self.client.request(req).await {
            Ok(resp) => Ok(resp.status() == StatusCode::OK),
            Err(_) => Ok(false),
        }
    }

    /// Get daemon status
    pub async fn status(&self) -> Result<DaemonStatus> {
        let url: Uri = format!("{}/status", self.config.base_url()).parse()?;
        let req = Request::get(url).body(Body::empty())?;

        let resp = self
            .client
            .request(req)
            .await
            .context("failed to connect to daemon")?;

        if resp.status() != StatusCode::OK {
            return Err(anyhow!("daemon returned status {}", resp.status()));
        }

        let body = hyper::body::to_bytes(resp.into_body()).await?;
        let status = serde_json::from_slice(&body)?;
        Ok(status)
    }

    /// Run an action and create a checkpoint
    pub async fn run_action(&self, req: RunActionRequest) -> Result<RunActionResponse> {
        let url: Uri = format!("{}/run", self.config.base_url()).parse()?;
        let body_str = serde_json::to_string(&req)?;
        let body = hyper::Body::from(body_str);

        let req = Request::post(url)
            .header("content-type", "application/json")
            .body(body)?;

        let resp = self
            .client
            .request(req)
            .await
            .context("failed to connect to daemon")?;

        let status = resp.status();
        let body = to_bytes(resp.into_body()).await?;

        if status != StatusCode::ACCEPTED && status != StatusCode::OK {
            let error: serde_json::Value = serde_json::from_slice(&body)?;
            return Err(anyhow!(
                "action failed: {}",
                error.get("error").unwrap_or(&serde_json::json!("unknown error"))
            ));
        }

        let response = serde_json::from_slice(&body)?;
        Ok(response)
    }

    /// Get list of snapshots
    pub async fn list_snapshots(&self) -> Result<Vec<Snapshot>> {
        let url: Uri = format!("{}/snapshots", self.config.base_url()).parse()?;
        let req = Request::get(url).body(hyper::Body::empty())?;

        let resp = self
            .client
            .request(req)
            .await
            .context("failed to connect to daemon")?;

        if resp.status() != StatusCode::OK {
            return Err(anyhow!("daemon returned status {}", resp.status()));
        }

        let body = to_bytes(resp.into_body()).await?;
        let json: serde_json::Value = serde_json::from_slice(&body)?;
        let snapshots = serde_json::from_value(json["snapshots"].clone())?;
        Ok(snapshots)
    }

    /// Get a specific snapshot
    pub async fn get_snapshot(&self, id: &str) -> Result<Snapshot> {
        let url: Uri = format!("{}/snapshots/{}", self.config.base_url(), id).parse()?;
        let req = Request::get(url).body(hyper::Body::empty())?;

        let resp = self
            .client
            .request(req)
            .await
            .context("failed to connect to daemon")?;

        if resp.status() != StatusCode::OK {
            return Err(anyhow!(
                "snapshot not found: {} (status {})",
                id,
                resp.status()
            ));
        }

        let body = to_bytes(resp.into_body()).await?;
        let snapshot = serde_json::from_slice(&body)?;
        Ok(snapshot)
    }

    /// Checkout a snapshot (restore workspace to that state)
    pub async fn checkout(&self, snapshot_id: &str) -> Result<()> {
        let url: Uri = format!(
            "{}/snapshots/{}/checkout",
            self.config.base_url(),
            snapshot_id
        )
        .parse()?;
        let req = Request::post(url).body(hyper::Body::empty())?;

        let resp = self
            .client
            .request(req)
            .await
            .context("failed to connect to daemon")?;

        if resp.status() != StatusCode::OK && resp.status() != StatusCode::ACCEPTED {
            let body = to_bytes(resp.into_body()).await?;
            let error: serde_json::Value = serde_json::from_slice(&body)?;
            return Err(anyhow!("checkout failed: {}", error));
        }

        Ok(())
    }

    /// Get diff between two snapshots
    pub async fn diff(&self, from_id: Option<&str>, to_id: Option<&str>) -> Result<DiffSummary> {
        let mut url = format!("{}/diff", self.config.base_url());
        let mut query_parts = vec![];

        if let Some(id) = from_id {
            query_parts.push(format!("from={}", id));
        }
        if let Some(id) = to_id {
            query_parts.push(format!("to={}", id));
        }

        if !query_parts.is_empty() {
            url.push('?');
            url.push_str(&query_parts.join("&"));
        }

        let url: Uri = url.parse()?;
        let req = Request::get(url).body(hyper::Body::empty())?;

        let resp = self
            .client
            .request(req)
            .await
            .context("failed to connect to daemon")?;

        if resp.status() != StatusCode::OK {
            return Err(anyhow!("diff failed with status {}", resp.status()));
        }

        let body = to_bytes(resp.into_body()).await?;
        let diff = serde_json::from_slice(&body)?;
        Ok(diff)
    }

    /// Get action history
    pub async fn get_actions(&self, limit: usize) -> Result<Vec<ActionRecord>> {
        let url: Uri = format!("{}/actions?limit={}", self.config.base_url(), limit).parse()?;
        let req = Request::get(url).body(hyper::Body::empty())?;

        let resp = self
            .client
            .request(req)
            .await
            .context("failed to connect to daemon")?;

        if resp.status() != StatusCode::OK {
            return Err(anyhow!("failed to get actions with status {}", resp.status()));
        }

        let body = to_bytes(resp.into_body()).await?;
        let json: serde_json::Value = serde_json::from_slice(&body)?;
        let actions = serde_json::from_value(json["actions"].clone())?;
        Ok(actions)
    }
}

impl Default for ChakravyuhClient {
    fn default() -> Self {
        Self::new()
    }
}
