# Chakravyuh + Claude Desktop Integration Guide

This guide shows how to integrate **Chakravyuh** with **Claude Desktop** using the Model Context Protocol (MCP).

## Prerequisites

- [Claude Desktop](https://claude.ai/download) installed
- Chakravyuh built: `cargo build --release`
- macOS, Linux, or Windows (WSL2)

## Quick Setup

### Option 1: Automated Setup (Recommended)

```bash
# Make the setup script executable
chmod +x ./scripts/setup-claude-desktop.sh

# Run the setup script
./scripts/setup-claude-desktop.sh

# Start the daemon (in a separate terminal)
./scripts/start-daemon.sh
```

### Option 2: Manual Setup

#### Step 1: Start the Chakravyuh Daemon

The Chakravyuh MCP server communicates with a background daemon that manages your workspace.

```bash
# Terminal 1: Start the daemon
./scripts/start-daemon.sh --root /path/to/your/workspace
```

The daemon will start on `http://localhost:9090`.

#### Step 2: Configure Claude Desktop

Edit the Claude Desktop configuration file:

**macOS:**
```bash
nano ~/Library/Application\ Support/Claude/claude_desktop_config.json
```

**Linux:**
```bash
nano ~/.config/Claude/claude_desktop_config.json
```

Add the Chakravyuh MCP server to the `mcpServers` section:

```json
{
  "mcpServers": {
    "chakravyuh": {
      "command": "/path/to/chakravyuh/target/release/chakravyuh-mcp",
      "args": [
        "--host", "127.0.0.1",
        "--port", "3000",
        "--daemon-host", "127.0.0.1",
        "--daemon-port", "9090"
      ],
      "disabled": false
    }
  }
}
```

Replace `/path/to/chakravyuh` with the actual path to your chakravyuh repository (e.g., `/Users/aravind.mallapureddy/acreed/chakravyuh`).

#### Step 3: Restart Claude Desktop

Close and reopen Claude Desktop. You should see "Chakravyuh" appear in the available tools when you open a new conversation.

## Available Tools

Once integrated, Claude Desktop has access to:

### 1. `chakravyuh.run_action`
Execute a command in the workspace and create a checkpoint.

**Example:**
```
Run: python train.py --epochs 10
Memory limit: 2048 MB
CPU limit: 80%
Message: Training iteration 5
```

### 2. `chakravyuh.checkout_snapshot`
Restore the workspace to a previous state.

**Example:**
```
Restore to snapshot: a1b2c3d4-e5f6-7890-abcd-ef1234567890
```

### 3. `chakravyuh.diff_snapshots`
See what changed between two snapshots.

**Example:**
```
Show diff from initial snapshot to latest
```

### 4. `chakravyuh.list_snapshots`
View all available snapshots and their timestamps.

### 5. `chakravyuh.get_status`
Check the daemon health and current workspace state.

### 6. `chakravyuh.restore_path` (NEW!)
Restore a deleted file or directory (recursively for directories).

**Example:**
```
Restore directory: src/
Restore file: config.json
```

## Workflow Example

### Use Case: Experiment with ML Training

1. **Start with initial state:**
   ```
   Claude: "Initialize a Python ML training script"
   ```
   Claude creates the script and takes a snapshot.

2. **Run first training:**
   ```
   Claude: "Run training with batch size 32"
   ```
   Chakravyuh runs the command, captures outputs, creates a checkpoint.

3. **Check what changed:**
   ```
   Claude: "Show me what files were created"
   ```
   Chakravyuh shows the diff.

4. **Try a different approach:**
   ```
   Claude: "Change batch size to 64 and rerun"
   ```
   New command, new snapshot created.

5. **Go back if needed:**
   ```
   Claude: "Go back to the batch size 32 version"
   ```
   Chakravyuh restores that snapshot.

6. **Restore accidental deletions:**
   ```
   Claude: "I accidentally deleted the models/ directory, restore it"
   ```
   Chakravyuh restores all files that were in `models/` directory.

## Features Implemented (Feb 2026)

### 1. Atomic Snapshots & Locks
- Uses advisory lock files to prevent concurrent write corruption
- Writes snapshots to temp files, then atomically renames (POSIX systems)
- Ensures HEAD always points to a valid snapshot
- Maximum 1-second wait for lock acquisition

### 2. Smart Diffing with Index
- Saves `{snapshot_id}.index.json` for each snapshot
- Tracks file hashes for faster incremental diffs (future optimization)
- Falls back to full scan for correctness
- Enables future mtime-based fast path without re-hashing unchanged files

### 3. Directory Restore (NEW!)
- `restore dir/` restores all deleted files under that directory tree
- `restore file.txt` still works for single files
- Example: `restore src/models/` restores all deleted files under that path
- Recursive restoration in a single command

## Troubleshooting

### Claude Desktop can't find the tool

1. Check that the daemon is running:
   ```bash
   curl http://localhost:9090/health
   ```
   
2. Verify the MCP server binary exists:
   ```bash
   ls -la /path/to/chakravyuh/target/release/chakravyuh-mcp
   ```

3. Check the Claude Desktop logs:
   - macOS: `~/Library/Logs/Claude/`
   - Linux: `~/.config/Claude/logs/`

4. Make sure the binary is executable:
   ```bash
   chmod +x /path/to/chakravyuh/target/release/chakravyuh-mcp
   ```

### Daemon not responding

1. Restart the daemon:
   ```bash
   pkill -f chakravyuhd
   ./scripts/start-daemon.sh
   ```

2. Check if port 9090 is already in use:
   ```bash
   lsof -i :9090
   ```

3. Verify health:
   ```bash
   curl -i http://127.0.0.1:9090/health
   ```

### "Failed to acquire lock" error

This happens if two runs try to execute simultaneously. Chakravyuh prevents concurrent modifications to ensure data consistency. If you see this error, try again after the current operation completes.

## Performance Tips

- **Large workspaces:** The first snapshot scan may take a few seconds for repos with thousands of files
- **Incremental diffs:** Future versions will use the snapshot index to avoid re-hashing unchanged files
- **Cgroup limits:** On Linux, resource limits work best with cgroups v2; set delegation in systemd-user.conf if needed
- **Directory restore:** Restoring large directories with thousands of files may take a moment for I/O operations

## Next Steps

1. **Run setup script**: `./scripts/setup-claude-desktop.sh`
2. **Start daemon**: `./scripts/start-daemon.sh`
3. **Restart Claude Desktop**
4. **Create new conversation** and use Chakravyuh tools

## Getting Help

- Check logs: See troubleshooting section above
- Review tool definitions: See `chakravyuh-mcp/src/tools.rs`
- Test daemon directly: Use `curl` commands to test HTTP endpoints
- Build from source: `cargo build --release`
