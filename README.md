# chakravyuh (Day-1 MVP)

A "git-like" workspace checkpointing tool for running untrusted agent actions:
- checkpoint before/after every run
- content-addressed store (CAS) for recovery
- reversible deletions (restore from CAS)
- best-effort cgroups v2 resource limits (Linux)

## Quick start
```bash
cargo build --release
./target/release/chakravyuh init
./target/release/chakravyuh run -- bash -lc "echo hi > a.txt && rm a.txt"
./target/release/chakravyuh diff
./target/release/chakravyuh restore a.txt
./target/release/chakravyuh diff
./target/release/chakravyuh log