# Chakravyuh Integration Overview

This guide helps you find the **right way to use chakravyuh** based on your needs.

---

## Quick Path Selector

| **You are:** | **Your easiest path:** | **Learn more:** |
|---|---|---|
| **A Linux/macOS user who wants to try it locally** | CLI - just 3 commands | [Quick Start](#1-local-cli-simplest) |
| **Using Claude Desktop or VS Code Copilot** | MCP Setup - run setup script | [Claude/Copilot Setup](#2-ai-assistants-claude--copilot) |
| **Building a Python/Node script or tool** | HTTP Daemon + curl/requests | [Daemon + Script](#3-daemon--http-api) |
| **Working with Rust** | Rust Client Library | [Rust Library](#4-rust-application-library) |
| **Running in Docker/Kubernetes** | Docker container integration | [Containers](#5-containers--kubernetes) |

---

## 1. Local CLI (Simplest)

**Best for:** Personal use, experimentation, shell scripts

**Setup:**
```bash
cargo build --release
./target/release/chakravyuh init
```

**Use:**
```bash
# Run a command and create a checkpoint
./target/release/chakravyuh run -- python train.py

# See what changed
./target/release/chakravyuh diff

# View history
./target/release/chakravyuh log

# Restore something you deleted
./target/release/chakravyuh restore path/to/file
```

**Pros:**
- Zero configuration needed
- Works wherever you can run Rust binaries
- Fastest for single-user, local workflows

**Cons:**
- CLI only (no programmatic API)
- Single machine only

**→ Full guide:** [Quick Start in Readme](../../README.md#quick-start)

---

## 2. AI Assistants (Claude + Copilot)

**Best for:** Interactive workflow, AI-powered workspace management

### Claude Desktop or VS Code Copilot

**Setup (One-time, ~2 minutes):**
```bash
# Start the daemon
./scripts/start-daemon.sh

# Run the setup script for your tool
./scripts/setup-claude-desktop.sh    # For Claude Desktop
./scripts/setup-vscode-copilot.sh    # For VS Code Copilot

# Restart Claude Desktop or VS Code
```

**Use in Claude:**
```
Claude: "@chakravyuh Initialize workspace"
Claude: "@chakravyuh Run: python generate_data.py"
Claude: "@chakravyuh What changed?"
Claude: "@chakravyuh Restore src/"
```

**Pros:**
- Use natural language to interact with chakravyuh
- AI assistant understands context and can make suggestions
- No CLI typing needed
- Works with reasoning

**Cons:**
- Requires running the daemon in background
- Daemon must be accessible to Claude/VS Code

**→ Full setup guide:** [Integration Quick Start](./QUICKSTART.md)

---

## 3. Daemon + HTTP API

**Best for:** Scripts, containers, multi-machine workflows, CI/CD pipelines

**Setup:**
```bash
# Terminal 1: Start daemon
./target/release/chakravyuhd --host 0.0.0.0 --port 9090 --root /path/to/workspace

# Terminal 2: Use from anywhere
curl -X POST http://localhost:9090/run \
  -H "Content-Type: application/json" \
  -d '{
    "command": ["python", "script.py"],
    "cpu_percent": 50,
    "mem_mb": 2048,
    "message": "Ran script v5"
  }'
```

**Use from Python:**
```python
import requests

resp = requests.post('http://localhost:9090/run', json={
    'command': ['python', 'train.py'],
    'cpu_percent': 80,
    'mem_mb': 4096,
    'message': 'Training run #5'
})
snapshot_id = resp.json()['snapshot_id']
```

**Use from bash script:**
```bash
#!/bin/bash
for i in {1..10}; do
  curl -X POST http://localhost:9090/run \
    -H "Content-Type: application/json" \
    -d "{\"command\": [\"python\", \"experiment.py\", \"--run=$i\"]}"
  sleep 2
done
```

**Pros:**
- Works from any language (curl, Python, Node, etc.)
- Perfect for CI/CD and automation
- Multi-machine capable (daemon on one server, clients elsewhere)
- Resource limits enforced per action
- Auditable through HTTP

**Cons:**
- Need to run daemon continuously
- Network overhead for local usage

**→ Full guide:** [Integration Guide](../INTEGRATION_GUIDE.md)

---

## 4. Rust Application (Library)

**Best for:** Rust agents, embedded tools, native performance

**Add to Cargo.toml:**
```toml
[dependencies]
chakravyuh-client = { path = "../chakravyuh-client" }
tokio = { version = "1", features = ["full"] }
```

**Use in your code:**
```rust
use chakravyuh_client::ChakravyuhClient;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = ChakravyuhClient::new("http://localhost:9090");
    
    let response = client.run_action(
        vec!["python", "train.py"],
        Some(100),  // cpu_percent
        Some(8192), // mem_mb
        Some("Training run #1"),
    ).await?;
    
    println!("Snapshot: {}", response.snapshot_id.unwrap());
    Ok(())
}
```

**Pros:**
- Type-safe Rust API
- Best performance
- No network overhead (can embed daemon)
- Full async/await support

**Cons:**
- Rust-only
- Requires running daemon separately

**→ Example:** [Client Usage Example](../../examples/client_usage.rs)

---

## 5. Containers + Kubernetes

**Best for:** Cloud deployments, multi-container apps, production

### Docker

```dockerfile
FROM rust:latest
WORKDIR /chakravyuh
COPY . .
RUN cargo build --release
ENTRYPOINT ["./target/release/chakravyuhd", "--host", "0.0.0.0", "--port", "9090"]
```

### Kubernetes

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: workspace-with-checkpoints
spec:
  containers:
  - name: chakravyuhd
    image: chakravyuh:latest
    ports:
    - containerPort: 9090
    volumeMounts:
    - name: workspace
      mountPath: /workspace

  - name: worker
    image: my-worker:latest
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

**Pros:**
- Scales with your infrastructure
- Works in cloud (AWS, GCP, Azure, etc.)
- Portable across environments
- Easy to monitor and restart

**Cons:**
- Additional deployment complexity
- Need to manage daemon lifecycle

**→ Full guide:** [Integration Guide - Kubernetes](../INTEGRATION_GUIDE.md#scenario-d-kubernetes-job)

---

## Comparison Table

| Feature | CLI | AI (MCP) | HTTP API | Rust Lib | Containers |
|---------|-----|---------|----------|----------|------------|
| **Setup time** | 30 sec | 5 min | 2 min | 10 min | 15 min |
| **Learning curve** | Easiest | Easy | Medium | Medium | Medium |
| **Performance** | Best | Good | Good | Best | Good |
| **Scalability** | Single machine | Single machine | Multi-machine | Single daemon | Multi-machine |
| **Language** | Any shell | English | Any | Rust only | Any |
| **Production-ready** | ✅ | ✅ | ✅ (with auth) | ✅ | ⚠️ (configure as needed) |

---

## Switching Between Paths

You can use **multiple paths simultaneously** in the same workspace!

```bash
# Terminal 1: Run daemon
./target/release/chakravyuhd --port 9090

# Terminal 2: Use CLI
./target/release/chakravyuh init
./target/release/chakravyuh run -- echo "hello"

# Terminal 3: Use HTTP API
curl http://localhost:9090/snapshots

# Terminal 4: Use Claude Desktop
# Use @chakravyuh in chat
```

All use the same `.chakravyuh/` store - fully compatible.

---

## Next Steps

1. **Not sure which path?** Start with [Local CLI](#1-local-cli-simplest) - takes 30 seconds
2. **Want AI help?** Use [Claude/Copilot](#2-ai-assistants-claude--copilot)
3. **Building automation?** Choose [HTTP API](#3-daemon--http-api) or [Rust](#4-rust-application-library)
4. **Going to production?** Check [Containers](#5-containers--kubernetes)

See the [main README](../../README.md#getting-started-pick-your-path) for more context.
