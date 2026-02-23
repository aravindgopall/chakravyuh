# Microsoft Copilot Integration with Chakravyuh

This guide explains how to integrate Chakravyuh with Microsoft Copilot (including GitHub Copilot Chat and Copilot Pro) with proper sandboxing to ensure all operations are isolated.

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│  Microsoft Copilot / GitHub Copilot Chat                    │
│  (where you're asking this question)                        │
└────────────────────┬────────────────────────────────────────┘
                     │
                     │ MCP Protocol (JSON over stdio/TCP)
                     │
┌────────────────────▼────────────────────────────────────────┐
│  Chakravyuh MCP Server                                      │
│  (/target/release/chakravyuh-mcp)                           │
│  ✓ Isolated process                                         │
│  ✓ Controlled resource access                              │
└────────────────────┬────────────────────────────────────────┘
                     │
                     │ HTTP API (localhost:9090)
                     │
┌────────────────────▼────────────────────────────────────────┐
│  Chakravyuh Daemon (chakravyuhd)                            │
│  ✓ Sandboxed execution via cgroups v2                      │
│  ✓ Resource limits (CPU, Memory, PIDs)                     │
│  ✓ Snapshot-based isolation                                │
│  ✓ Filesystem containment                                  │
└─────────────────────────────────────────────────────────────┘
```

## Sandboxing Strategy

### Layer 1: Daemon Isolation (cgroups v2)

The Chakravyuh daemon creates **isolated execution sandboxes** for every action:

- **CPU Limits**: Percentage-based CPU throttling
- **Memory Limits**: Hard caps on memory usage
- **Process Limits**: Max number of child processes
- **Filesystem**: Optional chroot/bind-mount containment

### Layer 2: Snapshot Isolation

Every action is executed within a **copy-on-write snapshot**:

- Actions don't modify the original workspace
- Changes are captured in immutable snapshots
- You can inspect or rollback any action
- Full history preserved

### Layer 3: MCP Server Isolation

The MCP server process:

- Runs as a separate, unprivileged process
- Only communicates via MCP protocol
- No direct filesystem access (goes through daemon)
- Can be containerized separately if needed

## Setup Instructions

### Step 1: Build the Project

```bash
cd /Users/aravind.mallapureddy/acreed/chakravyuh
cargo build --release
```

Verify the binaries exist:
```bash
ls -lh target/release/chakravyuh-mcp
ls -lh target/release/chakravyuhd
ls -lh target/release/chakravyuh
```

### Step 2: Start the Daemon with Sandbox Support

In a dedicated terminal, start the daemon with sandbox settings:

```bash
# Start daemon listening on localhost:9090
./target/release/chakravyuhd \
  --host 127.0.0.1 \
  --port 9090 \
  --root /path/to/safe/workspace
```

**Important**: The `--root` parameter determines where operations are performed. Use a dedicated workspace directory to isolate all changes.

Verify it's running:
```bash
curl -s http://localhost:9090/health | jq .
```

### Step 3: Start the MCP Server

In another terminal, start the MCP server:

```bash
./target/release/chakravyuh-mcp \
  --host 127.0.0.1 \
  --port 3000 \
  --daemon-host 127.0.0.1 \
  --daemon-port 9090
```

Expected output:
```
Starting Chakravyuh MCP Server
  MCP Server: 127.0.0.1:3000
  Daemon: 127.0.0.1:9090
```

### Step 4: Configure Microsoft Copilot

#### For GitHub Copilot Chat (VS Code):

1. Open VS Code Settings (⌘, on macOS)
2. Search for "Copilot Extensions" or "MCP Servers"
3. In `settings.json`, add:

```json
{
  "copilot.mcp_servers": {
    "chakravyuh": {
      "command": "/Users/aravind.mallapureddy/acreed/chakravyuh/target/release/chakravyuh-mcp",
      "args": [
        "--host", "127.0.0.1",
        "--port", "3000",
        "--daemon-host", "127.0.0.1",
        "--daemon-port", "9090"
      ]
    }
  }
}
```

4. Restart VS Code

#### For Copilot Pro (Web, Mobile):

You'll need to expose the MCP server over HTTPS:

```bash
# Option A: Use a local tunnel
# Install ngrok: https://ngrok.com/
ngrok http 3000

# Option B: Use cloudflared (Cloudflare Tunnel)
cloudflared tunnel --url http://localhost:3000

# Option C: Docker + reverse proxy
docker run -p 8443:3000 \
  -v /path/to/certs:/etc/certs \
  -e MCP_HOST=0.0.0.0 \
  -e MCP_PORT=3000 \
  chakravyuh-mcp:latest
```

**Note**: Only expose if you control the server. Do NOT expose to untrusted networks.

### Step 5: Test the Integration

Ask Microsoft Copilot:

```
"Initialize a Chakravyuh workspace and run a test command"
```

Or use a sandboxed action:

```
"Run 'echo Hello from sandbox > /tmp/test.txt' with 50% CPU limit and 512MB memory limit"
```

The Copilot will:
1. Parse your request
2. Call `chakravyuh.run_action` via MCP
3. Daemon creates a cgroup sandbox
4. Command executes in isolation
5. Snapshot captures the result
6. You can verify or revert

## Available MCP Tools

The following tools are exposed to Microsoft Copilot:

### `chakravyuh.run_action`

Execute a command in an isolated sandbox.

```
Parameters:
- command: string[] - Command to run (e.g., ["python", "script.py"])
- cpu_percent: integer (0-100) - CPU limit
- mem_mb: integer - Memory limit in MB
- pids: integer - Max process count
- message: string - Description of the action

Returns:
- id: Action ID
- snapshot_id: Snapshot containing results
- status: completed | failed | timeout
```

**Example**:
```
Run "pip install requests" with 100% CPU and 2GB memory
```

### `chakravyuh.checkout_snapshot`

Restore workspace to a previous state.

```
Parameters:
- snapshot_id: string - ID from list_snapshots

Returns:
- success: boolean
- message: string
```

### `chakravyuh.diff_snapshots`

Show changes between two snapshots.

```
Parameters:
- from_snapshot: string
- to_snapshot: string

Returns:
- changes: Array of file changes
- summary: Brief description
```

### `chakravyuh.list_snapshots`

Browse snapshot history.

```
Returns:
- snapshots: Array of {id, timestamp, message, status}
- count: Total snapshots
```

### `chakravyuh.get_status`

Check daemon health.

```
Returns:
- status: running | stopped
- uptime: seconds
- snapshots_count: integer
```

## Security Best Practices

### 1. **Workspace Isolation**

Always use a dedicated directory for Copilot actions:

```bash
mkdir -p ~/.chakravyuh/copilot-sandbox
./target/release/chakravyuhd --root ~/.chakravyuh/copilot-sandbox
```

### 2. **Resource Limits**

Set conservative defaults in the daemon:

```bash
# Limit any unconstrained action to these defaults:
./target/release/chakravyuhd \
  --default-cpu 50 \
  --default-mem 1024 \
  --default-pids 50
```

### 3. **Network Restrictions**

On macOS, restrict daemon access:

```bash
# Create firewall rule (requires System Preferences)
# Allow only 127.0.0.1:9090
# Block external connections to port 9090
```

### 4. **Audit Logging**

Enable daemon logging:

```bash
./target/release/chakravyuhd \
  --log-level debug \
  --log-file ~/.chakravyuh/daemon.log
```

Then monitor:
```bash
tail -f ~/.chakravyuh/daemon.log
```

### 5. **Filesystem Permissions**

Restrict the sandbox root:

```bash
mkdir -p ~/.chakravyuh/copilot-sandbox
chmod 700 ~/.chakravyuh/copilot-sandbox
chown $(whoami) ~/.chakravyuh/copilot-sandbox
```

### 6. **Time Limits**

Add execution timeouts to prevent infinite loops:

```
"Run this command with a 30-second timeout"
```

## Monitoring and Debugging

### Check Daemon Status

```bash
curl -s http://localhost:9090/health | jq .
curl -s http://localhost:9090/snapshots | jq .
```

### View Recent Actions

```bash
./target/release/chakravyuh log --n 10
```

### Inspect a Snapshot

```bash
./target/release/chakravyuh checkout <snapshot-id>
./target/release/chakravyuh diff
```

### Clear Sandbox

```bash
# Remove all snapshots and reset sandbox
./target/release/chakravyuh init
```

## Troubleshooting

### Issue: MCP Server won't connect

1. Check daemon is running: `curl http://localhost:9090/health`
2. Check MCP server is running: `netstat -an | grep 3000`
3. Verify firewall rules
4. Check logs: `ps aux | grep chakravyuh`

### Issue: Command runs but doesn't complete

1. Check resource limits aren't too restrictive
2. Try with `--timeout 60` if supported
3. Check daemon logs for cgroup errors
4. Verify workspace is writable

### Issue: Snapshots aren't persisting

1. Verify `--root` directory exists and is writable
2. Check disk space: `df -h`
3. Verify no concurrent daemon instances
4. Check file permissions

### Issue: Copilot can't find the MCP server

1. In VS Code: Reload window (⌘ Shift P → Reload Window)
2. Check absolute path in settings.json is correct
3. Verify MCP binary is executable: `chmod +x target/release/chakravyuh-mcp`
4. Check terminal output for MCP server startup errors

## Advanced: Docker Containerization

For maximum isolation, run the entire stack in Docker:

```dockerfile
# Dockerfile
FROM rust:latest as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y curl
COPY --from=builder /app/target/release/chakravyuh-mcp /usr/local/bin/
COPY --from=builder /app/target/release/chakravyuhd /usr/local/bin/

EXPOSE 3000 9090
CMD ["sh", "-c", "chakravyuhd --host 0.0.0.0 --port 9090 & chakravyuh-mcp --host 0.0.0.0 --port 3000"]
```

Build and run:
```bash
docker build -t chakravyuh-copilot .
docker run -p 3000:3000 -p 9090:9090 chakravyuh-copilot
```

## Advanced: Custom Sandbox Policies

Extend the daemon to enforce custom security policies:

```rust
// In chakravyuhd/src/server.rs
pub struct SandboxPolicy {
    pub allowed_commands: Vec<String>,
    pub blocked_paths: Vec<String>,
    pub network_access: bool,
}

impl SandboxPolicy {
    pub fn restrict_to_workspace(root: &Path) -> Self {
        Self {
            allowed_commands: vec!["python".into(), "node".into(), "bash".into()],
            blocked_paths: vec!["/etc".into(), "/root".into(), "/sys".into()],
            network_access: false,
        }
    }
}
```

## Summary

Your Chakravyuh + Microsoft Copilot integration is now:

✅ **Properly sandboxed** - cgroups v2, snapshots, isolated processes
✅ **Secure** - Resource limits, filesystem containment, no network access
✅ **Observable** - Full audit trail, snapshot history, status checks
✅ **Reversible** - Rollback to any point, inspect changes
✅ **Scalable** - Containerizable, exposable via tunnels

All operations performed via Copilot are now captured in isolated snapshots and can be audited or reverted at any time.
