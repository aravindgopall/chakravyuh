//! Example: Using chakravyuh-client to interact with daemon
//! 
//! Run this with:
//! ```bash
//! # Terminal 1: Start daemon
//! cargo run -p chakravyuhd -- --port 9090
//! 
//! # Terminal 2: Run example
//! cargo run --example client_usage
//! ```

use chakravyuh_client::{
    ChakravyuhClient, ClientConfig, RunActionRequest,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Create client with custom config
    let config = ClientConfig::new("127.0.0.1", 9090)
        .with_timeout(30);
    let client = ChakravyuhClient::with_config(config);

    println!("=== Chakravyuh Client Example ===\n");

    // 1. Health check
    println!("1. Checking daemon health...");
    match client.health().await {
        Ok(true) => println!("   ✓ Daemon is healthy!\n"),
        Ok(false) => println!("   ✗ Daemon is not responding\n"),
        Err(e) => {
            eprintln!("   Error: {}", e);
            eprintln!("   Make sure to run: cargo run -p chakravyuhd\n");
            return Ok(());
        }
    }

    // 2. Get daemon status
    println!("2. Getting daemon status...");
    match client.status().await {
        Ok(status) => {
            println!("   Workspace root: {}", status.root);
            println!("   Status: {}\n", status.status);
        }
        Err(e) => eprintln!("   Error: {}\n", e),
    }

    // 3. List snapshots
    println!("3. Listing snapshots...");
    match client.list_snapshots().await {
        Ok(snapshots) => {
            if snapshots.is_empty() {
                println!("   No snapshots yet\n");
            } else {
                for snapshot in snapshots.iter().take(3) {
                    println!("   - {} ({})", snapshot.id, snapshot.timestamp);
                }
                println!("   (showing first 3 of {})\n", snapshots.len());
            }
        }
        Err(e) => eprintln!("   Error: {}\n", e),
    }

    // 4. Run an action
    println!("4. Running an action...");
    let action = RunActionRequest {
        command: vec!["echo".into(), "Hello from client!".into()],
        cpu_percent: Some(25),
        mem_mb: Some(256),
        pids: Some(100),
        message: Some("Client example action".into()),
    };

    match client.run_action(action).await {
        Ok(response) => {
            println!("   Action ID: {}", response.id);
            println!("   Status: {}", response.status);
            if let Some(snapshot_id) = response.snapshot_id {
                println!("   Snapshot ID: {}\n", snapshot_id);
            }
        }
        Err(e) => eprintln!("   Error: {}\n", e),
    }

    // 5. Get action history
    println!("5. Getting recent actions...");
    match client.get_actions(5).await {
        Ok(actions) => {
            if actions.is_empty() {
                println!("   No actions recorded yet\n");
            } else {
                for action in actions {
                    println!("   - {} at {}", action.id, action.timestamp);
                }
                println!();
            }
        }
        Err(e) => eprintln!("   Error: {}\n", e),
    }

    // 6. Get diff (if snapshots exist)
    println!("6. Getting diff...");
    match client.diff(None, None).await {
        Ok(diff) => {
            println!("   Added files: {}", diff.added_files);
            println!("   Modified files: {}", diff.modified_files);
            println!("   Deleted files: {}", diff.deleted_files);
            println!("   Size delta: {} bytes\n", diff.total_size_delta);
        }
        Err(e) => eprintln!("   Error: {}\n", e),
    }

    println!("=== Example Complete ===");
    Ok(())
}
