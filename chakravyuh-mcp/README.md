# Chakravyuh MCP Server

This crate provides MCP (Model Context Protocol) integration for Chakravyuh, enabling seamless integration with Claude Desktop and other MCP-compatible clients.

## Overview

The MCP server wraps the Chakravyuh HTTP API and exposes all operations as MCP tools, allowing Claude Desktop to interact with workspace checkpoints, snapshots, and history directly.

## Features

- **Tool-based API**: 5 core tools for workspace management
- **Configuration Management**: Flexible host/port configuration
- **Resource Streaming**: Access snapshots as resources
- **Claude Desktop Compatible**: Works with Claude Desktop's MCP integration
- **Type-safe**: Full type definitions for all operations

## Building

```bash
cd chakravyuh-mcp
cargo build --release
```

## Running the MCP Server

### Basic Usage

```bash
./target/release/chakravyuh-mcp
```

Default configuration:
- MCP Server: `127.0.0.1:3000`
- Chakravyuh Daemon: `127.0.0.1:9090`

### Custom Configuration

```bash
./target/release/chakravyuh-mcp \
  --host 0.0.0.0 \
  --port 3000 \
  --daemon-host localhost \
  --daemon-port 9090
```

## Available Tools

### 1. `chakravyuh.run_action`

Execute an action in the workspace and create a checkpoint snapshot.

**Parameters:**
- `command` (required): Command and arguments as array of strings
- `cpu_percent` (optional): CPU limit as percentage
- `mem_mb` (optional): Memory limit in MB
- `pids` (optional): Process ID limit
- `message` (optional): Custom message for this action

**Example:**
```json
{
  "command": ["python", "train.py"],
  "cpu_percent": 50,
  "mem_mb": 512,
  "message": "Training iteration 5"
}
```

### 2. `chakravyuh.checkout_snapshot`

Restore the workspace to a specific snapshot.

**Parameters:**
- `snapshot_id` (required): ID of the snapshot to restore

**Example:**
```json
{
  "snapshot_id": "abc-def-123"
}
```

### 3. `chakravyuh.diff_snapshots`

Get the diff between two snapshots.

**Parameters:**
- `from_id` (optional): Source snapshot ID (defaults to parent)
- `to_id` (optional): Target snapshot ID (defaults to HEAD)

**Example:**
```json
{
  "from_id": "snap-1",
  "to_id": "snap-2"
}
```

### 4. `chakravyuh.list_snapshots`

List all snapshots in the workspace.

**Parameters:** None

**Example:**
```json
{}
```

### 5. `chakravyuh.get_status`

Get the current status of the daemon.

**Parameters:** None

**Example:**
```json
{}
```

## Resources

The MCP server provides access to resources:

### `chakravyuh://snapshots`

Read-only resource providing the complete list of snapshots in JSON format.

## Claude Desktop Integration

### Configuration

To use with Claude Desktop, add the following to your `claude_desktop_config.json`:

```json
{
  "mcp_servers": {
    "chakravyuh": {
      "command": "/path/to/chakravyuh-mcp",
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

### Usage in Claude

Once configured, you can use Chakravyuh in conversations:

```
I need to:
1. Run a Python training script with resource limits
2. Check what files changed
3. Restore a previous checkpoint if needed

Please use the chakravyuh tools to help with this.
```

Claude will have access to:
- `chakravyuh.run_action` - Execute commands
- `chakravyuh.checkout_snapshot` - Restore states
- `chakravyuh.diff_snapshots` - Analyze changes
- `chakravyuh.list_snapshots` - Browse history
- `chakravyuh.get_status` - Check daemon health

## API Protocol

The MCP server communicates via JSON over TCP. Requests and responses follow the MCP specification.

### Message Format

```json
{
  "method": "tools/call",
  "params": {
    "name": "chakravyuh.run_action",
    "arguments": {
      "command": ["echo", "hello"],
      "message": "test"
    }
  }
}
```

## Testing

Run the test suite:

```bash
cargo test -p chakravyuh-mcp
```

Current test coverage includes:
- Configuration management (6 tests)
- MCP server functionality (5 tests)
- Tool schema definitions (6 tests)

All 17 tests passing.

## Architecture

### Main Components

- **`lib.rs`**: Core configuration and exports
- **`mcp_server.rs`**: MCP protocol implementation and request handling
- **`tools.rs`**: Tool definitions and handler implementations
- **`main.rs`**: Binary entry point with CLI argument parsing

### Request Flow

```
Client Request
    ↓
TCP Connection Handler
    ↓
Request Parser (JSON)
    ↓
Method Router
    ↓
Tool/Resource Handler
    ↓
Chakravyuh Client API Call
    ↓
Response Generator
    ↓
Send to Client
```

## Performance Considerations

- Each client connection is handled in a separate async task
- Tool calls are async and non-blocking
- Daemon communication uses HTTP/1.1 keep-alive
- No state is maintained between requests

## Error Handling

The server provides detailed error messages:

```json
{
  "error": "Failed to run action: daemon connection refused",
  "type": "error"
}
```

Common errors:
- Daemon connection failures
- Invalid parameters
- Tool execution failures
- Resource not found

## Future Enhancements

- [ ] WebSocket support for long-running operations
- [ ] Snapshot streaming for large changesets
- [ ] Batch tool execution
- [ ] Event subscriptions
- [ ] Performance metrics and monitoring
- [ ] Caching layer for frequently accessed snapshots

## License

Same as Chakravyuh main project.

## Contributing

See main Chakravyuh repository for contribution guidelines.
