use anyhow::{Context, Result};
use std::{fs, path::PathBuf};

/// Best-effort cgroups v2 manager.
/// Works only if /sys/fs/cgroup is writable (root or delegated subtree).
pub struct Cgroup {
    pub path: PathBuf,
}

impl Cgroup {
    pub fn try_create(name: &str) -> Result<Option<Self>> {
        let base = PathBuf::from("/sys/fs/cgroup");
        if !base.exists() {
            return Ok(None);
        }

        // Put everything under /sys/fs/cgroup/chakravyuh/<name>
        let ag = base.join("chakravyuh");
        if let Err(_e) = fs::create_dir_all(&ag) {
            // no permission => ignore
            return Ok(None);
        }

        let path = ag.join(name);
        if let Err(_e) = fs::create_dir_all(&path) {
            return Ok(None);
        }

        Ok(Some(Self { path }))
    }

    pub fn apply_limits(
        &self,
        cpu_percent: Option<u64>,
        mem_mb: Option<u64>,
        pids: Option<u64>,
    ) -> Result<()> {
        // CPU: cpu.max expects "quota period" in microseconds.
        // We'll use period=100000 (100ms). quota = percent * period / 100.
        if let Some(p) = cpu_percent {
            let period = 100_000u64;
            let quota = (p.saturating_mul(period)) / 100;
            fs::write(self.path.join("cpu.max"), format!("{quota} {period}\n"))
                .with_context(|| "failed to write cpu.max")?;
        }

        if let Some(mb) = mem_mb {
            let bytes = mb.saturating_mul(1024 * 1024);
            fs::write(self.path.join("memory.max"), format!("{bytes}\n"))
                .with_context(|| "failed to write memory.max")?;
        }

        if let Some(p) = pids {
            fs::write(self.path.join("pids.max"), format!("{p}\n"))
                .with_context(|| "failed to write pids.max")?;
        }

        Ok(())
    }

    pub fn add_pid(&self, pid: u32) -> Result<()> {
        fs::write(self.path.join("cgroup.procs"), format!("{pid}\n"))
            .with_context(|| "failed to write cgroup.procs")?;
        Ok(())
    }

    pub fn cleanup(self) -> Result<()> {
        // Best-effort. Might fail if processes still exist.
        let _ = fs::remove_dir(&self.path);
        Ok(())
    }
}