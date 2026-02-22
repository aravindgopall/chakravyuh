# Chakravyuh Project Structure

## Overview

Chakravyuh is organized as a **Rust workspace** with multiple specialized crates following best practices for project organization.

## Workspace Structure

```
chakravyuh/
├── Cargo.toml                          # Workspace root configuration
├── Cargo.lock                          # Dependency lock file
├── chakravyuh-core/                    # Core library crate
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs                      # Core library root
│       ├── types.rs                    # Shared types (Limits, etc)
│       ├── cgroup.rs                   # Linux cgroup integration
│       ├── fs.rs                       # Filesystem utilities
│       └── store/                      # Snapshot store implementation
│           ├── mod.rs                  # Store main module
│           ├── cas.rs                  # Content-addressed storage
│           ├── diff.rs                 # Diff computation
│           └── model.rs                # Data models
│
├── chakravyuh-cli/                     # CLI binary crate
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs                     # Binary entry point
│       └── cli.rs                      # CLI argument definitions
│
├── chakravyuhd/                        # Daemon HTTP server crate
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs                     # Daemon entry point
│       ├── cli.rs                      # Daemon CLI arguments
│       ├── server.rs                   # HTTP server implementation
│       └── tests.rs                    # Tests
│
├── chakravyuh-client/                  # HTTP client library crate
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs                      # Client library root
│       └── http_client.rs              # HTTP client implementation
│
├── chakravyuh-mcp/                     # MCP server crate (Claude Desktop)
│   ├── Cargo.toml
│   ├── README.md                       # MCP-specific documentation
│   ├── manifest.json                   # Claude Desktop manifest
│   └── src/
│       ├── lib.rs                      # MCP library root
│       ├── main.rs                     # MCP server entry point
│       ├── mcp_server.rs               # MCP protocol implementation
│       └── tools.rs                    # Tool definitions
│
├── examples/                           # Example code
│   └── client_usage.rs                 # Example: using the client library
│
├── README.md                           # Main project documentation
├── INTEGRATION_GUIDE.md                # Integration scenarios guide
├── TEST_STATUS.md                      # Test coverage report
├── MCP_IMPLEMENTATION.md               # MCP implementation details
└── MCP_COMPLETION_SUMMARY.md           # MCP completion summary
```

## Crate Descriptions

### 1. `chakravyuh-core`
**Type:** Library Crate  
**Purpose:** Core checkpointing functionality  
**Exports:**
- `Chakravyuh` - Main store interface
- `Limits` - Resource limit configuration
- `store` - Snapshot store implementation
- `cgroup` - Resource management
- `fs` - Filesystem utilities

**Dependencies:** Minimal (anyhow, serde, chrono, walkdir, sha2, hex, uuid)

### 2. `chakravyuh-cli` (published as `chakravyuh`)
**Type:** Binary Crate  
**Purpose:** Command-line interface  
**Entry Point:** `src/main.rs`  
**Features:**
- CLI argument parsing
- Local workspace management
- Full command support

**Dependencies:**
- `chakravyuh-core` - Core functionality
- `clap` - CLI framework
- `anyhow` - Error handling

### 3. `chakravyuhd`
**Type:** Binary Crate  
**Purpose:** Background daemon service  
**Entry Point:** `src/main.rs`  
**Features:**
- HTTP server (configurable host:port)
- RESTful API
- Integration with core

**Dependencies:**
- `chakravyuh-core` - Core functionality
- `hyper` - HTTP server
- `tokio` - Async runtime

### 4. `chakravyuh-client`
**Type:** Library Crate  
**Purpose:** HTTP client for daemon communication  
**Use Case:** Programmatic access to daemon  
**Features:**
- Async HTTP client
- Type-safe operations
- Configuration management

**Dependencies:**
- `hyper` - HTTP client
- `tokio` - Async runtime
- `serde_json` - JSON handling

### 5. `chakravyuh-mcp`
**Type:** Binary/Library Crate  
**Purpose:** MCP server for Claude Desktop integration  
**Entry Point:** `src/main.rs`  
**Features:**
- MCP protocol implementation
- Tool definitions for Claude
- Resource streaming

**Dependencies:**
- `chakravyuh-client` - Daemon communication
- `tokio` - Async runtime
- `clap` - CLI framework

## Workspace Configuration

### Shared Dependencies
All crates use workspace-level dependency management via `Cargo.toml`:

```toml
[workspace.dependencies]
anyhow = "1.0"
tokio = { version = "1.35", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
# ... etc
```

### Workspace Resolver
Uses resolver version 2 for better dependency resolution across crates.

## Build and Test Commands

### Building
```bash
# Build all crates
cargo build --all

# Build specific crate
cargo build -p chakravyuh-core

# Release build
cargo build --all --release
```

### Testing
```bash
# Test all crates
cargo test --all

# Test specific crate
cargo test -p chakravyuh-core

# Run with output
cargo test --all -- --nocapture
```

### Running Binaries
```bash
# CLI
cargo run -p chakravyuh -- --help

# Daemon
cargo run -p chakravyuhd -- --port 9090

# MCP Server
cargo run -p chakravyuh-mcp -- --host 0.0.0.0 --port 3000
```

## Dependency Graph

```
chakravyuh-cli
  └── chakravyuh-core
        ├── fs
        ├── cgroup
        └── store

chakravyuhd
  └── chakravyuh-core
  
chakravyuh-mcp
  └── chakravyuh-client
        └── (HTTP client for communication)

Examples
  └── chakravyuh-client
```

## Type Organization

### Shared Types (`chakravyuh-core::types`)
- `Limits` - Resource limits for action execution
  - `cpu_percent` - CPU quota
  - `mem_mb` - Memory limit
  - `pids` - Process limit
  - `timeout_s` - Timeout in seconds

### Store Models (`chakravyuh-core::store::model`)
- `Snapshot` - Workspace snapshot
- `ActionRecord` - Action execution record
- `HeadRef` - Reference to HEAD snapshot

### Client Types (`chakravyuh-client`)
- `ChakravyuhClient` - HTTP client
- `ClientConfig` - Client configuration
- `RunActionRequest` - Action request
- `RunActionResponse` - Action response

## File Organization Best Practices

### One Responsibility Per File
- `lib.rs` - Module declarations and re-exports
- `main.rs` - Binary entry point only
- `types.rs` - Type definitions
- `feature.rs` - Feature implementation

### Module Structure
- `mod.rs` - Module root (if contains submodules)
- `submodule.rs` - Implementation files
- Tests inline with code using `#[cfg(test)]`

### Public API
Each crate's `lib.rs` declares:
- Public modules (`pub mod`)
- Re-exported types (`pub use`)
- Public functions and structures

## Testing Strategy

### Test Organization
- Unit tests in same file as code
- Integration tests as separate binaries (when needed)
- Test fixtures in `#[cfg(test)]` modules

### Test Coverage
- **chakravyuh-core**: 7 tests
- **chakravyuh-cli**: Tested via core
- **chakravyuhd**: 4 tests
- **chakravyuh-client**: 14 tests
- **chakravyuh-mcp**: 17 tests
- **Total**: 42 tests, all passing

## Workspace Members

All members are registered in root `Cargo.toml`:
```toml
[workspace]
members = [
    "chakravyuh-core",
    "chakravyuh-cli",
    "chakravyuhd",
    "chakravyuh-client",
    "chakravyuh-mcp"
]
```

## Development Workflow

### Adding a New Crate
1. Create directory: `mkdir chakravyuh-new`
2. Create Cargo.toml with workspace configuration
3. Create `src/lib.rs` or `src/main.rs`
4. Add to workspace members in root `Cargo.toml`
5. Add dependencies as needed

### Adding a New Dependency
1. Add to `[workspace.dependencies]` in root `Cargo.toml`
2. Reference in crate's `Cargo.toml`: `package.workspace = true`

### Publishing
Each crate can be published independently:
```bash
cd chakravyuh-core
cargo publish
```

## Guidelines for Maintenance

1. **Keep crates focused** - Each crate has a single responsibility
2. **Minimal dependencies** - Only include needed dependencies
3. **Public API stability** - Careful with breaking changes
4. **Cross-crate imports** - Use workspace dependencies
5. **Testing** - Maintain high test coverage

## Future Expansion

This structure supports adding:
- Additional integration crates (e.g., `chakravyuh-web`)
- Specialized tool crates
- Language bindings (Python, Go, etc.)
- Plugin system

Each would be a new workspace member with clear boundaries.

---

**Last Updated:** February 22, 2026
**Structure:** Multi-crate workspace (5 crates)
**Status:** Production Ready
