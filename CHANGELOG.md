# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-02-23

### Added

- **CLI (`chakravyuh`)**
  - Initialize workspace with `init` command
  - Run commands with automatic checkpointing via `run`
  - Show workspace status with `status`
  - View action history with `log`
  - Display diffs between snapshots with `diff`
  - Restore workspace to previous snapshots with `checkout`
  - Restore deleted files/directories with `restore`
  - Approve permanent deletions with `approve-delete`
  - Garbage collect unused blobs with `gc`
  - Show current HEAD with `head`
  - Show detailed snapshot info with `show`
  - List pending deletions with `pending-deletes`

- **Core Library (`chakravyuh-core`)**
  - Git-like checkpointing with monotonic snapshots
  - Content-addressed storage (CAS) for deduplication
  - Atomic snapshots with lock files
  - Reversible deletion with tombstone tracking
  - Resource limits via cgroups v2 (CPU, memory, PIDs)
  - Comprehensive audit log and history
  - Delta computation between snapshots

- **HTTP Daemon (`chakravyuhd`)**
  - RESTful API for workspace checkpointing
  - Endpoints: `/run`, `/status`, `/snapshots`, `/log`, `/diff`, `/checkout`, `/restore`
  - Configurable host and port
  - Health check endpoint

- **MCP Integration (`chakravyuh-mcp`)**
  - Model Context Protocol server for Claude Desktop
  - Tool definitions for all core operations
  - Claude Desktop setup script

- **HTTP Client (`chakravyuh-client`)**
  - Async HTTP client library
  - Type-safe request/response structures
  - Support for all daemon operations

- **Documentation**
  - Comprehensive README with quick start
  - Integration guide for multiple scenarios
  - Agent integration guide for autonomous tools
  - Project structure documentation
  - Contributing guidelines
  - Setup guides for Claude Desktop and VS Code Copilot

### Known Limitations

- **Sandboxing**: Not a hardened sandbox. Use docker/VM for stronger isolation.
- **Resource Limits**: Only enforced on Linux with cgroups v2
- **Windows/macOS**: Resource limiting not available; other features work normally
- **Workspace Size**: Performance degrades with very large workspaces (optimization planned)

### Security Notes

- Provides versioning, recovery, and auditing of workspace changes
- Not suitable as a security boundary without additional isolation
- All operations are auditable through the action log
- No authentication/authorization in v0.1 (planned for future)

