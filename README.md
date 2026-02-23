# chakravyuh (v0.1, Day-1 MVP)

**chakravyuh** is a **git-like, checkpointed workspace runtime** for running agent/tool actions with:
- **Monotonic checkpoints** (snapshot per action)
- **Audit log + diffs** for every run
- **Reversible deletions** (delete requires explicit approval to become permanent)
- **Best-effort resource limits** on Linux via **cgroups v2** (CPU/memory/pids)

> ⚠️ **Status:** v0.1 MVP — CLI and MCP fully functional, HTTP daemon partially stubbed. See [Open Source Readiness Review](docs/OPEN_SOURCE_REVIEW.md) for what needs work before public release.

> ⚠️ **Security note:** chakravyuh provides *versioning, recovery, and auditing* of workspace changes.  
> It is **not yet a hardened sandbox boundary** (no namespaces/seccomp/microVM isolation in v0.1).  
> If you want stronger isolation today, run chakravyuh inside a container/VM.

---

## Getting Started: Pick Your Path

### ⚠️ **Important for Agents**

If you're using chakravyuh with **autonomous agents** (Claude, AutoGPT, LangChain, etc.), they must be configured to run commands **through** chakravyuh, not directly. Otherwise, you get no checkpointing.

**→ See [Agent Integration Guide](docs/AGENT_INTEGRATION.md) for how to set this up.**

---

### 🚀 **Easiest: CLI (3 commands)**
Just want to use it locally? This is the simplest way:

```bash
cargo build --release
./target/release/chakravyuh init
./target/release/chakravyuh run -- bash -lc "echo hi > a.txt"
```

**→ Jump to [Quick Start](#quick-start) below for full CLI walkthrough**

---

### For Different Use Cases

- **🤖 Claude Desktop / VS Code Copilot users**  
  Integrate chakravyuh as an MCP server to use it with AI assistants directly.  
  **→ See [Integration Quick Start](docs/integration/QUICKSTART.md)**

- **💻 Developers / Script Writers**  
  Use the HTTP daemon to integrate with scripts, containers, or Kubernetes.  
  **→ See [Integration Guide](docs/INTEGRATION_GUIDE.md) for daemon + CLI combo**

- **🦀 Rust Developers**  
  Use chakravyuh as a library in your Rust applications.  
  **→ See [Rust Client Example](examples/client_usage.rs) and [Integration Guide](docs/INTEGRATION_GUIDE.md#scenario-c-rust-application-with-library)**

- **☸️ Kubernetes / Container Users**  
  Run chakravyuh in your container deployments.  
  **→ See [Kubernetes Example](docs/INTEGRATION_GUIDE.md#scenario-d-kubernetes-job)**

**→ Not sure which path is right for you?** See **[Integration Overview](docs/integration/OVERVIEW.md)** for a full comparison.

---

## Documentation

- **[Agent Integration Guide](docs/AGENT_INTEGRATION.md)** — **⭐ START HERE** — How to configure agents (Claude, Python, Node.js, etc.) to use chakravyuh for checkpointing
- **[Integration Overview](docs/integration/OVERVIEW.md)** — Choose your integration path (CLI, AI assistants, HTTP daemon, library, containers)
- **[Project Structure](docs/PROJECT_STRUCTURE.md)** — Architecture, crate layout, and module organization
- **[Integration Guide](docs/INTEGRATION_GUIDE.md)** — Deep dive into each integration scenario
- **[Integration Quick Start](docs/integration/QUICKSTART.md)** — Setup guides for Claude Desktop and VS Code Copilot
- **[MCP Implementation](docs/MCP_IMPLEMENTATION.md)** — Claude Desktop integration and tool specifications
- **[Contributing](docs/CONTRIBUTING.md)** — Development guidelines and contribution process

---

## Install

### Build from source
```bash
cargo build --release
./target/release/chakravyuh --help
````

(Recommended for now; later releases can provide `cargo install chakravyuh` and prebuilt binaries.)

---

## Quick start

### 1) Initialize the workspace store

```bash
./target/release/chakravyuh init
```

This creates `.chakravyuh/` in the current directory (the workspace store).

### 2) Run an action (creates a checkpoint)

```bash
./target/release/chakravyuh run -- bash -lc "echo hi > a.txt"
```

### 3) Inspect changes (diff from previous snapshot)

```bash
./target/release/chakravyuh diff
```

### 4) Show history

```bash
./target/release/chakravyuh log --n 20
```

---

## Deletion safety (git-like)

When a file is deleted during an action:

* the file disappears from the workspace view
* the content remains recoverable in the content-addressed store (CAS)
* deletions are **pending** until you explicitly approve them

### Example: delete → restore

```bash
./target/release/chakravyuh run -- bash -lc "rm -f a.txt"
./target/release/chakravyuh diff

# Bring it back
./target/release/chakravyuh restore a.txt
./target/release/chakravyuh diff
```

### Example: approve delete → garbage collect

```bash
# Mark a deleted path as approved for permanent deletion
./target/release/chakravyuh approve-delete a.txt

# Remove blobs that are no longer needed (simple GC)
./target/release/chakravyuh gc
```

---

## Rollback / time travel

You can restore the workspace to a previous snapshot:

```bash
./target/release/chakravyuh log --n 20
./target/release/chakravyuh checkout <snapshot-uuid>
```

`checkout` creates a safety backup of overwritten/removed files under:
`.chakravyuh/checkout-backups/<uuid>/`

---

## Resource-limited runs (Linux, best-effort)

On Linux with cgroups v2 permissions, you can apply limits per action:

```bash
./target/release/chakravyuh run --cpu-percent 50 --mem-mb 512 --pids 64 --timeout-s 10 -- \
  bash -lc "python -c 'print(123)'"
```

If chakravyuh cannot create/manage cgroups (e.g., no permission), it will warn and run without enforced limits.

---

## Configuration

Chakravyuh can be configured via environment variables or command-line flags. Here's an example configuration file (YAML format for reference):

```yaml
# chakravyuh-config.yaml
# Chakravyuh Daemon Configuration

# Server Settings
server:
  host: "127.0.0.1"          # Bind address (use 0.0.0.0 for external access)
  port: 9090                 # HTTP server port
  read_timeout_s: 30         # Request read timeout in seconds
  write_timeout_s: 30        # Response write timeout in seconds

# Workspace Settings
workspace:
  root: "/tmp/workspace"     # Root directory for workspace operations
  store_path: ".chakravyuh"  # Path to checkpoint store (relative to workspace root)
  max_snapshots: 1000        # Maximum snapshots to keep before cleanup
  gc_interval_s: 3600        # Garbage collection interval in seconds

# Resource Limits (applied to all runs unless overridden)
resource_limits:
  cpu_percent: 80            # CPU limit (percentage)
  mem_mb: 2048               # Memory limit in MB
  pids: 256                  # Max child processes
  timeout_s: 300             # Command timeout in seconds

# Logging
logging:
  level: "info"              # Log level: debug, info, warn, error
  format: "json"             # Output format: json or text
  file: null                 # Log file path (null = stdout)

# Storage
storage:
  cas_dir: ".chakravyuh/cas" # Content-addressed storage directory
  blob_compress: true        # Enable blob compression
  max_blob_size_mb: 1024     # Maximum individual blob size

# Security
security:
  enable_auth: false         # Enable API authentication (future)
  api_key: null              # API key for authentication
  cors_allowed_origins:      # CORS allowed origins
    - "http://localhost:3000"
    - "http://localhost:9090"

# Features
features:
  enable_audit_log: true     # Log all operations
  enable_cgroups: true       # Use cgroups for resource limits (Linux only)
  enable_snapshots: true     # Enable checkpointing
  enable_diff: true          # Enable diff computation
```

### Using Configuration

**Via environment variables:**
```bash
export CHAKRAVYUH_HOST=0.0.0.0
export CHAKRAVYUH_PORT=9090
export CHAKRAVYUH_ROOT=/workspace
./target/release/chakravyuhd
```

**Via command-line flags:**
```bash
./target/release/chakravyuhd \
  --host 0.0.0.0 \
  --port 9090 \
  --root /workspace \
  --log-level info
```

**Priority order:** CLI flags > Environment variables > Config file defaults

---

## Commands

* `init` — initialize workspace store
* `run -- <cmd...>` — run a tool/action and checkpoint results
* `diff [--snapshot <uuid>]` — show added/modified/deleted paths
* `log [--n N]` — show recent actions
* `status` — show HEAD snapshot and pending deletes
* `checkout <uuid>` — restore workspace to a snapshot
* `restore <path>` — restore a deleted path from CAS
* `approve-delete <path>` — mark a deletion as approved
* `gc` — garbage collect unreferenced blobs (simple)

---

## How it works (MVP)

* Every run creates a **new snapshot** of the workspace file tree.
* File contents are stored in a **content-addressed store (CAS)** keyed by SHA-256.
* Deletions become **tombstones** (recoverable until explicitly approved).
* Diffs are computed by comparing snapshot trees (simple scan-based approach in v0.1).

---

## Limitations (v0.1)

* Not a full sandbox boundary yet (no namespaces/seccomp/microVM isolation)
* Diffing uses workspace scans (may be slow on very large trees)
* cgroups limits require Linux + cgroups v2 + permission/delegation
* Network access is not restricted in v0.1 (run inside a VM/container if needed)

---

## Integrations

Chakravyuh can be integrated in multiple ways depending on your use case and infrastructure:

### Configuration 1: CLI-Only (Local Development)

**When to use:** Local development, simple scripts, direct workspace access

```bash
# Run a command directly with CLI
chakravyuh run --cpu-percent=50 --mem-mb=512 -- python train.py

# Check what changed
chakravyuh diff

# Revert to previous state
chakravyuh checkout <snapshot-id>

# List snapshots
chakravyuh log --n 10
```

**Integration code example (Rust):**
```rust
use std::process::Command;

fn run_action(cmd: &[&str]) -> Result<()> {
    let output = Command::new("chakravyuh")
        .args(&["run", "--"])
        .args(cmd)
        .output()?;
    
    println!("Action executed: {:?}", output.status);
    Ok(())
}
```

---

### Configuration 2: Daemon + HTTP API (Agent/Server Integration)

**When to use:** Running as a background service, REST API access, integration with agents like Claude

```bash
# Start the daemon on port 9090
chakravyuhd --port 9090 --root /workspace

# Daemon listens on http://localhost:9090
```

**HTTP Endpoints:**
- `POST /run` - Execute action and create checkpoint
- `GET /health` - Health check
- `GET /status` - Daemon status
- `GET /snapshots` - List all snapshots
- `GET /snapshots/{id}` - Get specific snapshot
- `POST /snapshots/{id}/checkout` - Restore workspace to snapshot
- `GET /diff?from={id}&to={id}` - Get diff between snapshots
- `GET /actions?limit=20` - Get recent actions

**cURL Examples:**
```bash
# Health check
curl http://localhost:9090/health

# Run an action
curl -X POST http://localhost:9090/run \
  -H "Content-Type: application/json" \
  -d '{
    "command": ["python", "train.py"],
    "cpu_percent": 50,
    "mem_mb": 512,
    "message": "Training run iteration 5"
  }'

# List snapshots
curl http://localhost:9090/snapshots

# Checkout a snapshot
curl -X POST http://localhost:9090/snapshots/abc-def-123/checkout
```

---

### Configuration 3: Rust Client Library (Programmatic Access)

**When to use:** Building Rust applications that need checkpointing, internal tools, agent libraries

Add to your `Cargo.toml`:
```toml
[dependencies]
chakravyuh-client = "0.1"
tokio = { version = "1.35", features = ["full"] }
```

**Usage:**
```rust
use chakravyuh_client::{ChakravyuhClient, RunActionRequest};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Connect to daemon
    let client = ChakravyuhClient::new();
    
    // Health check
    if client.health().await? {
        println!("Daemon is healthy!");
    }
    
    // Run an action
    let req = RunActionRequest {
        command: vec!["python".into(), "train.py".into()],
        cpu_percent: Some(50),
        mem_mb: Some(512),
        pids: None,
        message: Some("Training iteration 5".into()),
    };
    
    let response = client.run_action(req).await?;
    println!("Snapshot ID: {}", response.snapshot_id.unwrap_or_default());
    
    // List snapshots
    let snapshots = client.list_snapshots().await?;
    for snapshot in snapshots {
        println!("Snapshot {}: {}", snapshot.id, snapshot.timestamp);
    }
    
    // Checkout a snapshot
    client.checkout("some-snapshot-id").await?;
    
    // Get diff
    let diff = client.diff(None, None).await?;
    println!("Changes: {} added, {} modified, {} deleted",
        diff.added_files, diff.modified_files, diff.deleted_files);
    
    Ok(())
}
```

---

### Configuration 4: Claude Desktop Integration (MCP Server)

**When to use:** Running chakravyuh operations through Claude Desktop or other MCP clients

*Planned:* `chakravyuh-mcp` crate will provide:
- MCP server wrapping the HTTP API
- Claude Desktop plugin manifest
- Tool definitions for `run`, `checkout`, `diff`, `status`, etc.
- Streaming snapshot data

**Future example:**
```json
// In Claude Desktop config
{
  "mcp_servers": {
    "chakravyuh": {
      "command": "chakravyuh-mcp",
      "args": ["--port", "9090"]
    }
  }
}
```

Claude would then have access to:
- `chakravyuh.run_action` - Execute action with limits and create checkpoint
- `chakravyuh.checkout_snapshot` - Restore workspace state
- `chakravyuh.diff_snapshots` - Analyze changes
- `chakravyuh.list_snapshots` - Browse history
- `chakravyuh.get_status` - Check workspace state

---

### Configuration 5: Container/Kubernetes Integration

**When to use:** Running in CI/CD pipelines, Kubernetes pods, isolated environments

```dockerfile
FROM rust:latest as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm
COPY --from=builder /app/target/release/chakravyuhd /usr/local/bin/
EXPOSE 9090
CMD ["chakravyuhd", "--host", "0.0.0.0"]
```

**Kubernetes example:**
```yaml
apiVersion: v1
kind: Pod
metadata:
  name: agent-with-checkpoints
spec:
  containers:
  - name: chakravyuhd
    image: chakravyuh:latest
    ports:
    - containerPort: 9090
    volumeMounts:
    - name: workspace
      mountPath: /workspace
    env:
    - name: CHAKRAVYUH_ROOT
      value: /workspace
  
  - name: agent
    image: my-agent:latest
    env:
    - name: CHAKRAVYUH_API
      value: http://localhost:9090
    volumeMounts:
    - name: workspace
      mountPath: /workspace
  
  volumes:
  - name: workspace
    emptyDir: {}
```

---

## Example YAML Configuration Files

### Daemon Service Configuration

```yaml
# chakravyuh-service.yaml
apiVersion: v1
kind: Service
metadata:
  name: chakravyuh-service
  namespace: default
spec:
  selector:
    app: chakravyuh
  ports:
  - name: http
    protocol: TCP
    port: 9090
    targetPort: 9090
  type: ClusterIP
---
apiVersion: apps/v1
kind: Deployment
metadata:
  name: chakravyuh-deployment
  namespace: default
spec:
  replicas: 1
  selector:
    matchLabels:
      app: chakravyuh
  template:
    metadata:
      labels:
        app: chakravyuh
    spec:
      containers:
      - name: chakravyuhd
        image: chakravyuh:latest
        imagePullPolicy: Always
        ports:
        - name: http
          containerPort: 9090
        env:
        - name: CHAKRAVYUH_ROOT
          value: /workspace
        - name: CHAKRAVYUH_HOST
          value: "0.0.0.0"
        - name: CHAKRAVYUH_PORT
          value: "9090"
        volumeMounts:
        - name: workspace
          mountPath: /workspace
        resources:
          requests:
            memory: "256Mi"
            cpu: "250m"
          limits:
            memory: "512Mi"
            cpu: "500m"
        livenessProbe:
          httpGet:
            path: /health
            port: http
          initialDelaySeconds: 10
          periodSeconds: 10
      volumes:
      - name: workspace
        persistentVolumeClaim:
          claimName: chakravyuh-pvc
---
apiVersion: v1
kind: PersistentVolumeClaim
metadata:
  name: chakravyuh-pvc
  namespace: default
spec:
  accessModes:
  - ReadWriteOnce
  resources:
    requests:
      storage: 10Gi
```

### Agent + Chakravyuh Pod Configuration

```yaml
# agent-pod.yaml
apiVersion: v1
kind: Pod
metadata:
  name: ml-agent-with-checkpoints
  labels:
    app: ml-agent
spec:
  serviceAccountName: agent-account
  containers:
  - name: chakravyuhd
    image: chakravyuh:latest
    ports:
    - containerPort: 9090
      name: api
    env:
    - name: CHAKRAVYUH_ROOT
      value: /workspace
    volumeMounts:
    - name: workspace
      mountPath: /workspace
    - name: cache
      mountPath: /cache
    resources:
      requests:
        memory: "512Mi"
        cpu: "500m"
      limits:
        memory: "1Gi"
        cpu: "1000m"
  
  - name: agent
    image: my-agent:latest
    env:
    - name: CHAKRAVYUH_API
      value: http://localhost:9090
    - name: AGENT_LOG_LEVEL
      value: "info"
    volumeMounts:
    - name: workspace
      mountPath: /workspace
    - name: cache
      mountPath: /cache
    resources:
      requests:
        memory: "1Gi"
        cpu: "1000m"
      limits:
        memory: "2Gi"
        cpu: "2000m"
  
  volumes:
  - name: workspace
    emptyDir:
      sizeLimit: 5Gi
  - name: cache
    emptyDir:
      sizeLimit: 2Gi
  
  restartPolicy: OnFailure
```

---

### Configuration Comparison Table

| Feature | CLI | Daemon+HTTP | Rust Library | MCP | Container |
|---------|-----|----------|------|-----|-----------|
| **Use case** | Local dev | API services | Rust apps | Claude | CI/CD, K8s |
| **Setup complexity** | Minimal | Simple | Medium | Simple | Medium |
| **Real-time access** | Direct | Async API | Direct | Via MCP | Containerized |
| **Resource limits** | Full cgroups | Full cgroups | Full cgroups | Via daemon | Container limits |
| **Audit trail** | Local store | Centralized | Local store | Centralized | Containerized |
| **Multi-workspace** | Single | Multiple | Single | Single | Isolated |
| **Latency** | Very low | Network latency | Very low | Network latency | Container overhead |

---

## Roadmap

* Stronger isolation: namespaces + optional seccomp profiles
* `chakravyuh-mcp`: MCP server for Claude Desktop and other clients
* Faster diffs: incremental change tracking
* Deterministic replay mode (record tool versions + environment)
* Web UI dashboard for snapshot browsing and management
