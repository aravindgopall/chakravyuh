# Contributing to Chakravyuh

Thank you for your interest in contributing to Chakravyuh! This document provides guidelines and instructions for contributing.

## Code of Conduct

We are committed to providing a welcoming and inspiring community for all. Please be respectful and constructive in all interactions.

## Getting Started

### Prerequisites

- Rust 1.70 or later
- Git
- (Optional) Linux with cgroups v2 for testing resource limits

### Development Setup

```bash
# Clone the repository
git clone https://github.com/aravindgopall/chakravyuh.git
cd chakravyuh

# Build the project
cargo build

# Run tests
cargo test

# Build release binaries
cargo build --release
```

## Development Workflow

### 1. Creating a Branch

Create a feature branch for your work:

```bash
git checkout -b feature/your-feature-name
# or for bug fixes
git checkout -b fix/issue-description
```

### 2. Code Style

We follow Rust conventions enforced by `cargo fmt` and `cargo clippy`:

```bash
# Format your code
cargo fmt

# Check for common issues
cargo clippy -- -D warnings
```

### 3. Testing

All code contributions must include tests:

```bash
# Run the full test suite
cargo test

# Run tests for a specific crate
cargo test -p chakravyuh-core

# Run with output
cargo test -- --nocapture
```

### 4. Documentation

- Add doc comments to public APIs
- Update relevant documentation files in `docs/`
- Include examples for new features

```rust
/// Creates a checkpoint of the current workspace state.
///
/// # Arguments
/// * `message` - A description of the checkpoint for the audit log
///
/// # Returns
/// The UUID of the created snapshot
///
/// # Errors
/// Returns `StoreError` if the snapshot cannot be written
pub fn checkpoint(&mut self, message: &str) -> Result<String> {
    // implementation
}
```

## Pull Request Process

### Before Submitting

1. **Sync with main**: Ensure your branch is up to date
   ```bash
   git fetch origin
   git rebase origin/main
   ```

2. **Run full checks**:
   ```bash
   cargo fmt
   cargo clippy -- -D warnings
   cargo test
   ```

3. **Build release**:
   ```bash
   cargo build --release
   ```

### Submitting the PR

1. Push your branch to your fork
2. Create a Pull Request with:
   - Clear title describing the change
   - Description of what changed and why
   - Reference to any related issues (e.g., "Closes #123")
   - Test evidence if applicable

### PR Guidelines

- Keep PRs focused on a single concern
- Smaller PRs are reviewed faster
- Include test coverage for new features
- Update docs if behavior changes
- Use conventional commit messages:
  - `feat:` for new features
  - `fix:` for bug fixes
  - `refactor:` for code refactoring
  - `docs:` for documentation
  - `test:` for test improvements
  - `chore:` for maintenance

## Project Structure

See [PROJECT_STRUCTURE.md](PROJECT_STRUCTURE.md) for detailed information about the codebase organization.

### Key Modules

- **chakravyuh-core**: Core snapshot store, diffs, and CAS logic
- **chakravyuh-cli**: Command-line interface
- **chakravyuhd**: HTTP daemon server
- **chakravyuh-client**: Rust HTTP client library
- **chakravyuh-mcp**: Claude Desktop MCP server integration

## Areas for Contribution

### High Priority

- [ ] Performance improvements (faster diffs, CAS lookups)
- [ ] Better error messages and diagnostics
- [ ] Comprehensive documentation and examples
- [ ] Test coverage improvements

### Medium Priority

- [ ] Web UI for snapshot browsing
- [ ] Enhanced CLI with better formatting
- [ ] Additional platform support (Windows, macOS cgroups)
- [ ] Performance profiling and benchmarking

### Nice to Have

- [ ] Streaming snapshot data for large workspaces
- [ ] Deterministic replay mode
- [ ] Plugin system for custom actions
- [ ] Integration examples for popular frameworks

## Bug Reports

Found a bug? Please help us fix it by:

1. **Check existing issues** to avoid duplicates
2. **Provide details**:
   - Chakravyuh version
   - Operating system and kernel (for cgroup issues)
   - Steps to reproduce
   - Expected vs. actual behavior
   - Relevant output/logs

3. **Create an issue** with as much context as possible

## Feature Requests

Have an idea? We'd love to hear it:

1. **Check existing discussions** for similar ideas
2. **Describe the use case**: Why would this feature help?
3. **Provide context**: How would you use it?
4. **Consider the scope**: Does it fit Chakravyuh's mission?

## Review Process

- Code is reviewed by maintainers
- Feedback is constructive and aims to improve quality
- Reviewers will request changes if needed
- Once approved, the PR can be merged

## Release Process

Releases follow semantic versioning (MAJOR.MINOR.PATCH):

- **MAJOR**: Breaking changes
- **MINOR**: New features (backward compatible)
- **PATCH**: Bug fixes

## License

By contributing, you agree that your contributions will be licensed under the same license as Chakravyuh.

## Questions?

- Check the [Project Structure](PROJECT_STRUCTURE.md)
- Review the [Integration Guide](INTEGRATION_GUIDE.md)
- Open a discussion for questions

Thank you for helping make Chakravyuh better! 🚀
