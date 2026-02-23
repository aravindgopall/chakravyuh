# Agent Integration: Making Agents Use Chakravyuh

**Critical Issue:** Agents (Claude, AutoGPT, autonomous tools, etc.) will run commands directly by default—**bypassing chakravyuh entirely**. To get checkpointing, auditing, and recovery features, you must **configure agents to use chakravyuh as their execution layer**.

This guide shows how.

---

## The Core Problem

Without special configuration:
```python
# Agent does this
result = subprocess.run(["python", "train.py"])
# ❌ No checkpoint, no audit, no recovery
```

With chakravyuh:
```python
# Agent must do this instead
result = subprocess.run(["chakravyuh", "run", "--", "python", "train.py"])
# ✅ Creates snapshot, auditable, recoverable
```

---

## Solution: Configuration Patterns

Pick the pattern that matches your agent framework:

---

## 1. Claude Desktop / VS Code Copilot (Easiest)

Claude uses **MCP (Model Context Protocol)** to call tools. Chakravyuh provides an MCP server that has `run_action` as a tool.

**Setup:**
```bash
./scripts/setup-claude-desktop.sh
# OR
./scripts/setup-vscode-copilot.sh
```

**Result:** When Claude uses the `@chakravyuh` context, all commands automatically go through chakravyuh.

**Claude naturally uses it:**
```
You: "Run the training script and save results"

Claude: [uses @chakravyuh tool]
→ Calls: /run_action with command: ["python", "train.py"]
→ Creates checkpoint automatically
```

**No configuration needed by Claude—it's built-in.**

---

## 2. Python Agents (CrewAI, AutoGPT, etc.)

For Python-based autonomous agents, **wrap command execution through chakravyuh**:

### Option A: HTTP API Wrapper (Recommended)

```python
import requests
import subprocess
from typing import List

class ChakravyuhExecutor:
    """Wrapper that all agents use to execute commands"""
    
    def __init__(self, daemon_url: str = "http://localhost:9090"):
        self.daemon_url = daemon_url
    
    def run(self, command: List[str], message: str = None) -> dict:
        """Execute command through chakravyuh"""
        payload = {
            "command": command,
            "message": message or " ".join(command)
        }
        
        response = requests.post(
            f"{self.daemon_url}/run",
            json=payload,
            timeout=300
        )
        
        if response.status_code != 200:
            raise RuntimeError(f"Chakravyuh error: {response.text}")
        
        return response.json()
    
    def get_diff(self, snapshot_id: str = None) -> dict:
        """Get what changed"""
        params = {"snapshot": snapshot_id} if snapshot_id else {}
        return requests.get(
            f"{self.daemon_url}/diff",
            params=params
        ).json()
    
    def get_snapshots(self) -> list:
        """Get all snapshots"""
        return requests.get(f"{self.daemon_url}/snapshots").json()

# Agent configuration
EXECUTOR = ChakravyuhExecutor()

# Agent now uses this instead of subprocess.run()
def agent_run_command(cmd):
    result = EXECUTOR.run(cmd, message=" ".join(cmd))
    return result
```

**Usage in your agent:**
```python
# Instead of:
# os.system("python train.py")
# result = subprocess.run(["python", "train.py"])

# Agent does:
result = EXECUTOR.run(["python", "train.py"], message="Training model")
snapshot = result["snapshot_id"]
print(f"Created checkpoint: {snapshot}")
```

### Option B: Direct CLI Wrapping

```python
import subprocess

def run_with_checkpoint(command: list, message: str = None) -> dict:
    """Execute command with automatic checkpointing"""
    
    # Prepend chakravyuh
    full_cmd = ["chakravyuh", "run", "--"]
    full_cmd.extend(command)
    
    # Add message as metadata
    if message:
        full_cmd.extend(["--message", message])
    
    result = subprocess.run(full_cmd, capture_output=True)
    return {
        "return_code": result.returncode,
        "stdout": result.stdout.decode(),
        "stderr": result.stderr.decode()
    }

# Agent uses this
result = run_with_checkpoint(["python", "train.py"], "Training")
```

**Issue:** CLI method loses snapshot ID in output. HTTP method is better.

---

## 3. Node.js / TypeScript Agents

```typescript
import axios from 'axios';
import { spawn } from 'child_process';

class ChakravyuhExecutor {
  constructor(private daemonUrl: string = 'http://localhost:9090') {}

  async run(
    command: string[],
    message?: string
  ): Promise<{ snapshot_id: string; exit_code?: number }> {
    const payload = {
      command,
      message: message || command.join(' ')
    };

    const response = await axios.post(
      `${this.daemonUrl}/run`,
      payload
    );

    return response.data;
  }

  async getDiff(snapshotId?: string) {
    const params = snapshotId ? `?snapshot=${snapshotId}` : '';
    return axios.get(`${this.daemonUrl}/diff${params}`);
  }
}

// Agent configuration
const executor = new ChakravyuhExecutor();

// Agent uses it
const result = await executor.run(['python', 'train.py'], 'Training');
console.log(`Checkpoint: ${result.snapshot_id}`);
```

---

## 4. Bash Script Agents / Shell Loops

For scripts that run multiple commands:

```bash
#!/bin/bash

# Configuration: where is chakravyuh?
CHAKRAVYUH_BIN="./target/release/chakravyuh"
DAEMON_URL="http://localhost:9090"

# Function: run command with checkpoint
run_action() {
    local cmd="$@"
    local msg="${1##*/}"  # Extract script name for message
    
    # Option 1: Use CLI directly (simpler but no snapshot ID returned)
    $CHAKRAVYUH_BIN run -- $cmd
    
    # Option 2: Use HTTP API (get snapshot ID back)
    # curl -X POST $DAEMON_URL/run \
    #   -H "Content-Type: application/json" \
    #   -d "{\"command\": [\"${cmd}\"], \"message\": \"$msg\"}"
}

# Agent workflow
echo "Running experiment 1"
run_action python train.py --config config1.yaml

echo "Running experiment 2"
run_action python train.py --config config2.yaml

# Check what changed
$CHAKRAVYUH_BIN diff
$CHAKRAVYUH_BIN log --n 10
```

---

## 5. LangChain / LLM Framework Integration

Integrate chakravyuh as a custom **tool** in LangChain:

```python
from langchain.tools import tool
from langchain.agents import AgentExecutor, initialize_agent
from langchain.chat_models import ChatOpenAI
import requests

@tool
def chakravyuh_run(command: str, message: str = None) -> str:
    """Execute a command with automatic checkpointing via chakravyuh.
    
    Args:
        command: The command to execute (as a space-separated string)
        message: Optional description of the action
    
    Returns:
        Snapshot ID and exit code
    """
    cmd_list = command.split()
    
    response = requests.post(
        "http://localhost:9090/run",
        json={
            "command": cmd_list,
            "message": message or command
        },
        timeout=300
    )
    
    if response.status_code == 200:
        data = response.json()
        return f"✓ Snapshot {data['snapshot_id']}: {data.get('exit_code', '0')}"
    else:
        return f"✗ Error: {response.text}"

@tool
def chakravyuh_diff(snapshot_id: str = None) -> str:
    """Check what changed in current or specific snapshot"""
    params = {"snapshot": snapshot_id} if snapshot_id else {}
    response = requests.get("http://localhost:9090/diff", params=params)
    return response.json()

# LLM agent setup
llm = ChatOpenAI(model="gpt-4")
tools = [chakravyuh_run, chakravyuh_diff]
agent = initialize_agent(tools, llm, agent="zero-shot-react-description")

# Agent uses tools automatically
result = agent.run("Run training and tell me what files changed")
```

---

## 6. Kubernetes / Container Agents

For containerized agents, ensure chakravyuh daemon is accessible:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: agent-with-checkpoints
spec:
  containers:
  # Chakravyuh daemon (one instance shared by all agents)
  - name: chakravyuhd
    image: chakravyuh:latest
    args: ["chakravyuhd", "--host", "0.0.0.0", "--port", "9090"]
    ports:
    - containerPort: 9090
    volumeMounts:
    - name: workspace
      mountPath: /workspace

  # Agent container (runs your agent code)
  - name: agent
    image: my-agent:latest
    env:
    - name: CHAKRAVYUH_API
      value: "http://localhost:9090"  # ← Agent must use this
    volumeMounts:
    - name: workspace
      mountPath: /workspace
    command:
    - python
    - agent.py

  volumes:
  - name: workspace
    emptyDir: {}
```

**Agent code (agent.py):**
```python
import os
import requests

CHAKRAVYUH_API = os.getenv("CHAKRAVYUH_API")

def execute_task(cmd_list, message=""):
    """All agent commands go through chakravyuh"""
    response = requests.post(
        f"{CHAKRAVYUH_API}/run",
        json={"command": cmd_list, "message": message}
    )
    return response.json()

# Main agent loop
while True:
    task = get_next_task()  # Your agent's logic
    result = execute_task(task["command"], task["description"])
    print(f"Executed with snapshot {result['snapshot_id']}")
```

---

## Checklist: Did You Set Up Agent Integration?

- [ ] **Claude/Copilot?** → Ran setup script, daemon running on background
- [ ] **Python agent?** → Created `ChakravyuhExecutor` wrapper, all `subprocess.run()` calls replaced
- [ ] **Node.js agent?** → Created `ChakravyuhExecutor` class, using `executor.run()` for all commands
- [ ] **Bash script?** → Created `run_action()` function to wrap chakravyuh calls
- [ ] **LangChain?** → Registered `@tool def chakravyuh_run()` in agent
- [ ] **Kubernetes?** → Set `CHAKRAVYUH_API` env var, daemon accessible to agent containers
- [ ] **Daemon running?** → `curl http://localhost:9090/health` returns 200

---

## Key Principle

**Every command execution must go through chakravyuh.** The pattern is:

```
Agent Logic → Chakravyuh Executor → Chakravyuh Daemon → Actual Command
                                                       ↓
                                                    Checkpoint Created
```

If agents bypass chakravyuh, you get **no versioning, no recovery, no audit trail**.

---

## Verification

To verify agents are using chakravyuh:

```bash
# After agent runs a task
./target/release/chakravyuh log --n 5
# Should see entries with your agent's actions

./target/release/chakravyuh diff
# Should show files changed by agent

./target/release/chakravyuh snapshots
# Should list all snapshots from agent runs
```

If you see nothing, agents are running commands directly—**not through chakravyuh**.
