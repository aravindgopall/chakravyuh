# Chakravyuh Integration Guide

This guide shows how to integrate Chakravyuh into different scenarios.

## Quick Setup

### 1. Build everything
```bash
cargo build --release
```

### 2. Start the daemon
```bash
./target/release/chakravyuhd --port 9090 --root /path/to/workspace
```

### 3. Verify it's running
```bash
curl http://localhost:9090/health
```

---

## Integration Scenarios

### Scenario A: Claude + Chakravyuh via HTTP

Claude (via an MCP server wrapper) calls the HTTP API:

```bash
# Claude makes this request
curl -X POST http://localhost:9090/run \
  -H "Content-Type: application/json" \
  -d '{
    "command": ["python", "generate_data.py"],
    "cpu_percent": 50,
    "mem_mb": 2048,
    "message": "Generated training dataset v5"
  }'

# Response
{
  "id": "action-abc123",
  "snapshot_id": "snap-xyz789",
  "status": "completed"
}

# Claude can then query the snapshot
curl http://localhost:9090/snapshots/snap-xyz789
```

### Scenario B: Local Tool with CLI

A local script uses the CLI directly:

```bash
#!/bin/bash

# Initialize
chakravyuh init

# Run experiments in a loop
for i in {1..5}; do
  echo "Running experiment $i..."
  chakravyuh run --cpu-percent=75 --mem-mb=4096 -- \
    python train.py --config config_v$i.yaml
  
  # Check what changed
  chakravyuh diff
done

# Browse history
chakravyuh log --n 20

# Revert to a specific point
chakravyuh checkout <snapshot-id>
```

### Scenario C: Rust Application with Library

A Rust agent uses the client library:

```rust
use chakravyuh_client::{ChakravyuhClient, RunActionRequest};

pub struct DataPipeline {
    client: ChakravyuhClient,
}

impl DataPipeline {
    pub async fn process_batch(&self, batch_id: usize) -> anyhow::Result<String> {
        let req = RunActionRequest {
            command: vec!["python".into(), "pipeline.py".into(), format!("--batch={}", batch_id)],
            cpu_percent: Some(100),
            mem_mb: Some(8192),
            pids: Some(200),
            message: Some(format!("Processing batch {}", batch_id)),
        };
        
        let response = self.client.run_action(req).await?;
        Ok(response.snapshot_id.unwrap_or_default())
    }
}
```

### Scenario D: Kubernetes Job

Run Chakravyuh in Kubernetes with automatic checkpointing:

```yaml
apiVersion: batch/v1
kind: Job
metadata:
  name: ml-training-with-checkpoints
spec:
  template:
    spec:
      containers:
      - name: daemon
        image: chakravyuh:latest
        args: ["chakravyuhd", "--host", "0.0.0.0", "--port", "9090"]
        ports:
        - containerPort: 9090
        volumeMounts:
        - name: workspace
          mountPath: /workspace
      
      - name: trainer
        image: ml-trainer:latest
        env:
        - name: CHAKRAVYUH_API
          value: http://localhost:9090
        volumeMounts:
        - name: workspace
          mountPath: /workspace
        command:
        - /bin/bash
        - -c
        - |
          python -c "
          import requests
          import json
          
          # Run training with checkpoint
          resp = requests.post('http://localhost:9090/run', json={
            'command': ['python', 'train.py'],
            'cpu_percent': 100,
            'mem_mb': 16384,
            'message': 'K8s training job'
          })
          data = resp.json()
          print(f'Checkpoint: {data[\"snapshot_id\"]}')
          "
      
      volumes:
      - name: workspace
        emptyDir: {}
      restartPolicy: Never
```

### Scenario E: CI/CD Pipeline

Use Chakravyuh in GitHub Actions or GitLab CI:

```yaml
# .github/workflows/train.yml
name: Train Model with Checkpoints

on: [push]

jobs:
  train:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Build Chakravyuh
        run: cargo build --release
      
      - name: Start daemon
        run: ./target/release/chakravyuhd --port 9090 &
      
      - name: Wait for daemon
        run: sleep 2 && curl http://localhost:9090/health
      
      - name: Run training
        run: |
          curl -X POST http://localhost:9090/run \
            -H "Content-Type: application/json" \
            -d '{
              "command": ["python", "train.py"],
              "message": "CI training run #${{ github.run_number }}"
            }'
      
      - name: Get diff
        run: curl http://localhost:9090/diff | jq .
      
      - name: List snapshots
        run: curl http://localhost:9090/snapshots | jq .
      
      - name: Upload checkpoint
        run: |
          SNAPSHOT=$(curl http://localhost:9090/snapshots | jq -r '.snapshots[0].id')
          echo "Snapshot: $SNAPSHOT"
          # Save or upload checkpoint data...
```

---

## Configuration Patterns

### Pattern 1: Single Daemon, Multiple Clients

```
┌─────────────────────────────────────┐
│       Chakravyuhd Daemon            │
│       (Port 9090)                   │
│   Shared Workspace: /data/ml        │
└────────────────────┬────────────────┘
                     │
         ┌───────────┼───────────┐
         │           │           │
    ┌────▼──┐    ┌──▼────┐   ┌──▼────┐
    │Claude │    │Script │   │Agent  │
    │ HTTP  │    │ HTTP  │   │ HTTP  │
    └───────┘    └───────┘   └───────┘
```

Use when: Multiple processes need to checkpoint to the same workspace.

### Pattern 2: Agent-Local Daemon

```
┌────────────────────────────────────┐
│          Agent Container           │
│  ┌──────────────────────────────┐  │
│  │   Chakravyuhd               │  │
│  │   (localhost:9090)          │  │
│  │   Workspace: /tmp/work      │  │
│  └───────────────┬─────────────┘  │
│                  │                 │
│  ┌───────────────▼──────────────┐ │
│  │   Agent Logic               │ │
│  │   (HTTP to localhost:9090)  │ │
│  └─────────────────────────────┘ │
└────────────────────────────────────┘
```

Use when: Each agent should have isolated checkpoints.

### Pattern 3: Shared Store, CLI Access

```
┌────────────────────────────────────┐
│     Shared Chakravyuh Store        │
│    .chakravyuh/ (NFS/S3)           │
└─────────────────────────────────────┘
         │
    ┌────┼────┐
    │    │    │
┌───▼──┐ │ ┌─▼───┐
│CLI   │ │ │CLI  │
│Proc1 │ │ │Proc2│
└──────┘ │ └─────┘
         │
    ┌────▼──┐
    │  Web  │
    │  API  │
    └───────┘
```

Use when: Multiple processes share a workspace store but access it differently.

---

## Environment Variables

If implementing environment-based config:

```bash
export CHAKRAVYUH_ROOT=/path/to/workspace
export CHAKRAVYUH_HOST=127.0.0.1
export CHAKRAVYUH_PORT=9090
export CHAKRAVYUH_TIMEOUT_SECS=60

# Then start
chakravyuhd
```

---

## Troubleshooting

### Daemon won't start
```bash
# Check if port is in use
lsof -i :9090

# Kill existing process
pkill chakravyuhd

# Try different port
./target/release/chakravyuhd --port 9091
```

### Client can't connect
```bash
# Verify daemon is running
curl -v http://localhost:9090/health

# Check logs
journalctl -u chakravyuhd -f  # if using systemd
```

### cgroups limits not working
```bash
# Check cgroups v2 is enabled (Linux)
mount | grep cgroup2

# May need to run with elevated privileges
sudo ./target/release/chakravyuhd
```

---

## Next Steps

See [README.md](../README.md) for full documentation and the [Roadmap](../README.md#roadmap) section for planned features.
