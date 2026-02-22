//! Common types for Chakravyuh

/// Resource limits for action execution
#[derive(Debug, Clone)]
pub struct Limits {
    /// CPU quota percent (e.g. 50 means 50% of one CPU)
    pub cpu_percent: Option<u64>,

    /// Memory limit in MB
    pub mem_mb: Option<u64>,

    /// Max number of processes
    pub pids: Option<u64>,

    /// Wall clock timeout seconds
    pub timeout_s: Option<u64>,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            cpu_percent: None,
            mem_mb: None,
            pids: None,
            timeout_s: None,
        }
    }
}
