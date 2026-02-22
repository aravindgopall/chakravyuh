pub mod cas;
pub mod diff;
pub mod model;

use crate::{cgroup::Cgroup, fs, types::Limits};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use std::{
    collections::{HashMap, HashSet},
    fs as stdfs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};
use uuid::Uuid;

use cas::Cas;
use diff::{compute_delta, DeltaSummary};
use model::{ActionRecord, HeadRef, Snapshot};

pub struct Chakravyuh {
    root: PathBuf,
    dir: PathBuf,
    cas: Cas,
}

impl Chakravyuh {
    pub fn open_or_create(root: &Path) -> Result<Self> {
        let dir = root.join(fs::STORE_DIR);
        let cas = Cas::new(dir.join("objects"));
        Ok(Self {
            root: root.to_path_buf(),
            dir,
            cas,
        })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn init(&mut self) -> Result<()> {
        stdfs::create_dir_all(&self.dir)?;
        stdfs::create_dir_all(self.dir.join("snapshots"))?;
        stdfs::create_dir_all(self.dir.join("actions"))?;
        stdfs::create_dir_all(self.dir.join("refs"))?;
        stdfs::create_dir_all(self.dir.join("tmp"))?;
        stdfs::create_dir_all(self.dir.join("checkout-backups"))?;
        self.cas.init()?;

        // initialize HEAD if absent
        let head_path = self.dir.join("refs/HEAD.json");
        if !head_path.exists() {
            // create an initial snapshot from current workspace
            let snap = self.snapshot_from_workspace(None, "init")?;
            self.write_snapshot(&snap)?;
            self.write_head(&HeadRef { head: snap.id })?;
        }
        Ok(())
    }

    pub fn status(&self) -> Result<()> {
        let head = self.read_head()?;
        let snap = self.read_snapshot(&head.head)?;
        println!("Workspace: {}", self.root.display());
        println!("Store:     {}", self.dir.display());
        println!("HEAD:      {}", snap.id);
        println!("Message:   {}", snap.message);
        println!("Created:   {}", snap.created_at);
        println!("Parent:    {}", snap.parent.map(|p| p.to_string()).unwrap_or("-".into()));
        println!("Files:     {}", snap.tree.len());
        let pending = snap
            .tombstones
            .iter()
            .filter(|(_, t)| !t.approved)
            .count();
        println!("Pending deletes: {}", pending);
        Ok(())
    }

    pub fn log(&self, n: usize) -> Result<()> {
        let mut entries: Vec<(DateTime<Utc>, ActionRecord)> = Vec::new();
        for e in stdfs::read_dir(self.dir.join("actions"))? {
            let e = e?;
            if e.file_type()?.is_file() {
                let bytes = stdfs::read(e.path())?;
                if let Ok(rec) = serde_json::from_slice::<ActionRecord>(&bytes) {
                    entries.push((rec.started_at, rec));
                }
            }
        }
        entries.sort_by_key(|(t, _)| *t);
        entries.reverse();

        for (i, (_, rec)) in entries.into_iter().take(n).enumerate() {
            println!(
                "#{:02} {}  tool={}  exit={}  snapshot={}",
                i + 1,
                rec.started_at,
                rec.tool,
                rec.exit_code.map(|c| c.to_string()).unwrap_or("sig/timeout".into()),
                rec.new_snapshot
            );
            if let Some(sum) = &rec.delta {
                println!(
                    "     +{} ~{} -{} (pending -{})",
                    sum.added.len(),
                    sum.modified.len(),
                    sum.deleted.len(),
                    sum.deleted_pending
                );
            }
        }
        Ok(())
    }

    pub fn diff(&self, snapshot_opt: Option<&str>) -> Result<()> {
        let snap_id = if let Some(s) = snapshot_opt {
            Uuid::parse_str(s).context("invalid snapshot UUID")?
        } else {
            self.read_head()?.head
        };

        let snap = self.read_snapshot(&snap_id)?;
        let parent = match snap.parent {
            Some(p) => self.read_snapshot(&p)?,
            None => {
                println!("Snapshot has no parent; nothing to diff.");
                return Ok(());
            }
        };

        let delta = compute_delta(&parent, &snap);
        print_delta(&delta);
        Ok(())
    }

    pub fn run_action(&mut self, limits: Limits, cmd: Vec<String>) -> Result<()> {
        let head = self.read_head()?;
        let before = self.read_snapshot(&head.head)?;

        // Pre-scan and store all files into CAS (enables deletion recovery).
        let _ = self.snapshot_from_workspace(Some(before.id), "pre-run scan")?;

        let action_id = Uuid::new_v4();
        let started_at = Utc::now();
        let tool = cmd.get(0).cloned().unwrap_or_else(|| "<empty>".into());

        // Best-effort cgroup
        let cg_name = format!("action-{}", action_id);
        let mut cgroup = Cgroup::try_create(&cg_name)?;
        if let Some(cg) = cgroup.as_ref() {
            if let Err(e) = cg.apply_limits(limits.cpu_percent, limits.mem_mb, limits.pids) {
                eprintln!("[warn] failed to apply cgroup limits: {e}");
            }
        } else {
            eprintln!("[warn] cgroups not available or not permitted; running without enforced limits");
        }

        // Run process
        let child = {
            let mut c = Command::new(&cmd[0]);
            if cmd.len() > 1 {
                c.args(&cmd[1..]);
            }
            c.current_dir(&self.root)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            c.spawn().with_context(|| format!("failed to spawn {}", cmd[0]))?
        };

        if let Some(cg) = cgroup.as_ref() {
            let _ = cg.add_pid(child.id());
        }

        let timeout = limits.timeout_s.map(Duration::from_secs);
        let output = if let Some(t) = timeout {
            wait_with_timeout(child, t)?
        } else {
            child.wait_with_output().context("failed to wait on child")?
        };

        let finished_at = Utc::now();
        let exit_code = output.status.code();

        // Create after snapshot
        let after_snap = self.snapshot_from_workspace(Some(before.id), &format!("run: {}", cmd.join(" ")))?;
        self.write_snapshot(&after_snap)?;
        self.write_head(&HeadRef { head: after_snap.id })?;

        // Action record with delta summary
        let delta = compute_delta(&before, &after_snap);
        let summary = DeltaSummary::from_delta(&delta, &after_snap);

        let rec = ActionRecord {
            id: action_id,
            started_at,
            finished_at,
            tool,
            argv: cmd,
            exit_code,
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            prev_snapshot: before.id,
            new_snapshot: after_snap.id,
            delta: Some(summary),
        };

        self.write_action(&rec)?;

        // Cleanup cgroup best-effort
        if let Some(cg) = cgroup.take() {
            let _ = cg.cleanup();
        }

        // Print concise result
        println!("Action:   {}", rec.id);
        println!("Exit:     {}", rec.exit_code.map(|c| c.to_string()).unwrap_or("sig/timeout".into()));
        println!("Snapshot: {} -> {}", rec.prev_snapshot, rec.new_snapshot);
        if let Some(d) = rec.delta.as_ref() {
            println!("Changes:  +{} ~{} -{} (pending -{})",
                d.added.len(), d.modified.len(), d.deleted.len(), d.deleted_pending
            );
        }
        if !rec.stderr.trim().is_empty() {
            println!("--- stderr (tail) ---");
            let tail = tail_lines(&rec.stderr, 40);
            println!("{tail}");
        }

        Ok(())
    }

    pub fn checkout(&mut self, snapshot_str: &str) -> Result<()> {
        let target = Uuid::parse_str(snapshot_str).context("invalid snapshot UUID")?;
        let snap = self.read_snapshot(&target)?;

        // Backup any existing files that would be changed/removed
        let backup_id = Uuid::new_v4();
        let backup_dir = self.dir.join("checkout-backups").join(backup_id.to_string());
        stdfs::create_dir_all(&backup_dir)?;

        // Determine current files
        let cur_files = fs::list_files_rel(&self.root)?;
        let cur_set: HashSet<PathBuf> = cur_files.into_iter().collect();

        let target_set: HashSet<PathBuf> = snap.tree.keys().map(PathBuf::from).collect();

        // Files to remove (present now, not in target)
        for rel in cur_set.difference(&target_set) {
            fs::backup_existing_file(&self.root, rel, &backup_dir)?;
            // remove leftover empty dirs is ignored for MVP
        }

        // Files to write (in target)
        for (path_str, entry) in &snap.tree {
            let rel = PathBuf::from(path_str);

            // Backup if exists and differs (simple check: compare CAS hash vs current)
            let p = self.root.join(&rel);
            if p.exists() {
                let bytes = stdfs::read(&p).unwrap_or_default();
                let cur_hash = fs::sha256_bytes(&bytes);
                if cur_hash != entry.blob {
                    fs::backup_existing_file(&self.root, &rel, &backup_dir)?;
                }
            }

            // Write file from CAS
            fs::ensure_parent_dir(&self.root, &rel)?;
            let bytes = self.cas.get(&entry.blob)?;
            stdfs::write(self.root.join(&rel), bytes)?;
        }

        // Apply tombstones: ensure deleted paths are removed
        for (path_str, t) in &snap.tombstones {
            let rel = PathBuf::from(path_str);
            let p = self.root.join(&rel);
            if p.exists() {
                fs::backup_existing_file(&self.root, &rel, &backup_dir)?;
                let _ = stdfs::remove_file(p);
            }
            if t.approved {
                // nothing extra
            }
        }

        self.write_head(&HeadRef { head: snap.id })?;
        println!("Checked out snapshot {}", snap.id);
        println!("Backup of overwritten/removed files: {}", backup_dir.display());
        Ok(())
    }

    pub fn restore_path(&mut self, rel_str: &str) -> Result<()> {
        let head = self.read_head()?;
        let mut snap = self.read_snapshot(&head.head)?;

        let tomb = snap.tombstones.get(rel_str)
            .with_context(|| format!("path not found in tombstones: {rel_str}"))?
            .clone();

        // Restore file bytes from blob
        let bytes = self.cas.get(&tomb.blob)?;
        let rel = PathBuf::from(rel_str);
        fs::ensure_parent_dir(&self.root, &rel)?;
        stdfs::write(self.root.join(&rel), bytes)?;

        // Remove tombstone
        snap.tombstones.remove(rel_str);
        self.write_snapshot(&snap)?;

        println!("Restored {}", rel_str);
        Ok(())
    }

    pub fn approve_delete(&mut self, rel_str: &str) -> Result<()> {
        let head = self.read_head()?;
        let mut snap = self.read_snapshot(&head.head)?;

        let t = snap.tombstones.get_mut(rel_str)
            .with_context(|| format!("path not found in tombstones: {rel_str}"))?;
        t.approved = true;
        self.write_snapshot(&snap)?;
        println!("Approved delete: {}", rel_str);
        Ok(())
    }

    pub fn gc(&mut self) -> Result<()> {
        // Simple GC: keep any blob referenced by any snapshot tree OR any tombstone not approved.
        let mut keep: HashSet<String> = HashSet::new();

        for e in stdfs::read_dir(self.dir.join("snapshots"))? {
            let e = e?;
            if e.file_type()?.is_file() {
                let bytes = stdfs::read(e.path())?;
                if let Ok(snap) = serde_json::from_slice::<Snapshot>(&bytes) {
                    for v in snap.tree.values() {
                        keep.insert(v.blob.clone());
                    }
                    for t in snap.tombstones.values() {
                        if !t.approved {
                            keep.insert(t.blob.clone());
                        }
                    }
                }
            }
        }

        let removed = self.cas.gc(&keep)?;
        println!("GC removed {} blobs", removed);
        Ok(())
    }

    // ---------- internal helpers ----------

    fn snapshot_from_workspace(&mut self, parent: Option<Uuid>, message: &str) -> Result<Snapshot> {
        let id = Uuid::new_v4();
        let created_at = Utc::now();

        let mut tree = HashMap::new();

        let files = fs::list_files_rel(&self.root)?;
        for rel in files {
            let bytes = fs::read_file_bytes(&self.root, &rel)?;
            let blob = self.cas.put(&bytes)?;
            let size = bytes.len() as u64;
            tree.insert(
                rel.to_string_lossy().to_string(),
                model::TreeEntry { blob, size },
            );
        }

        // Derive tombstones by comparing with parent snapshot (if any)
        let mut tombstones = HashMap::new();
        if let Some(p) = parent {
            let prev = self.read_snapshot(&p)?;
            for (path, entry) in &prev.tree {
                if !tree.contains_key(path) {
                    tombstones.insert(
                        path.clone(),
                        model::Tombstone {
                            blob: entry.blob.clone(),
                            approved: false,
                            deleted_at: created_at,
                        },
                    );
                }
            }
            // Carry forward existing tombstones (if still deleted)
            for (path, t) in prev.tombstones {
                if !tree.contains_key(&path) {
                    tombstones.entry(path).or_insert(t);
                }
            }
        }

        Ok(Snapshot {
            id,
            parent,
            created_at,
            message: message.to_string(),
            tree,
            tombstones,
        })
    }

    fn read_head(&self) -> Result<HeadRef> {
        let bytes = stdfs::read(self.dir.join("refs/HEAD.json"))?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    fn write_head(&self, h: &HeadRef) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(h)?;
        stdfs::write(self.dir.join("refs/HEAD.json"), bytes)?;
        Ok(())
    }

    fn read_snapshot(&self, id: &Uuid) -> Result<Snapshot> {
        let bytes = stdfs::read(self.dir.join("snapshots").join(format!("{id}.json")))?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    fn write_snapshot(&self, s: &Snapshot) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(s)?;
        stdfs::write(self.dir.join("snapshots").join(format!("{}.json", s.id)), bytes)?;
        Ok(())
    }

    fn write_action(&self, a: &ActionRecord) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(a)?;
        stdfs::write(self.dir.join("actions").join(format!("{}.json", a.id)), bytes)?;
        Ok(())
    }
}

fn print_delta(d: &diff::Delta) {
    if d.added.is_empty() && d.modified.is_empty() && d.deleted.is_empty() {
        println!("No changes.");
        return;
    }
    if !d.added.is_empty() {
        println!("Added:");
        for p in &d.added {
            println!("  + {}", p);
        }
    }
    if !d.modified.is_empty() {
        println!("Modified:");
        for p in &d.modified {
            println!("  ~ {}", p);
        }
    }
    if !d.deleted.is_empty() {
        println!("Deleted:");
        for p in &d.deleted {
            println!("  - {}", p);
        }
    }
}

fn tail_lines(s: &str, n: usize) -> String {
    let lines: Vec<&str> = s.lines().collect();
    let start = lines.len().saturating_sub(n);
    lines[start..].join("\n")
}

fn wait_with_timeout(
    mut child: std::process::Child,
    timeout: std::time::Duration,
) -> anyhow::Result<std::process::Output> {
    use std::time::{Duration, Instant};

    let start = Instant::now();
    loop {
        if let Some(_status) = child.try_wait()? {
            // process is done; now consume child to collect stdout/stderr
            return child.wait_with_output().context("failed to collect output");
        }

        if start.elapsed() >= timeout {
            let _ = child.kill();
            return child
                .wait_with_output()
                .context("failed to collect output after kill");
        }

        std::thread::sleep(Duration::from_millis(25));
    }
}