use chakravyuh_core::Limits;
use clap::{Parser, Subcommand, Args};

#[derive(Parser, Debug)]
#[command(name = "chakravyuh", about = "Git-like checkpointing workspace for agent actions (MVP)")]
pub struct RootArgs {
    /// Workspace root directory (default: current directory)
    #[arg(long)]
    pub root: Option<std::path::PathBuf>,

    /// Workspace directory (alias for --root)
    #[arg(long, value_name = "DIR")]
    pub workspace: Option<std::path::PathBuf>,

    #[command(subcommand)]
    pub cmd: Cmd,
}

#[derive(Subcommand, Debug)]
pub enum Cmd {
    /// Initialize .chakravyuh store in workspace
    Init {
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Run a command as an "action" and create a checkpoint
    Run {
        #[command(flatten)]
        limits: LimitsCli,
        
        /// Output as JSON
        #[arg(long)]
        json: bool,
        
        /// Command after `--`, e.g. `chakravyuh run -- bash -lc "echo hi"`
        #[arg(required = true, trailing_var_arg = true)]
        cmd: Vec<String>,
    },

    /// Show current HEAD snapshot and basic info
    Status {
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Show recent actions
    Log {
        /// Number of entries
        #[arg(long, default_value_t = 20)]
        n: usize,
        
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Show diff between HEAD and its parent, or diff for a specific snapshot
    Diff {
        /// Snapshot id (UUID). If omitted: diff for HEAD vs parent.
        #[arg(long)]
        snapshot: Option<String>,
        
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Restore workspace to a snapshot
    Checkout {
        /// Snapshot id (UUID)
        snapshot: String,
    },

    /// Restore a path that was deleted (from CAS)
    Restore {
        /// Relative path inside workspace
        path: String,
    },

    /// Mark a deleted path as approved for permanent deletion
    ApproveDelete {
        /// Relative path inside workspace
        path: String,
    },

    /// Garbage collect unreferenced blobs (simple)
    Gc,

    /// Print HEAD snapshot UUID (git-like)
    Head,

    /// Show detailed snapshot information
    Show {
        /// Snapshot id (UUID)
        snapshot: String,
    },

    /// List pending deletes
    PendingDeletes,
}

#[derive(Args, Debug, Clone)]
pub struct LimitsCli {
    /// CPU quota percent (e.g. 50 means 50% of one CPU)
    #[arg(long)]
    pub cpu_percent: Option<u64>,

    /// Memory limit in MB
    #[arg(long)]
    pub mem_mb: Option<u64>,

    /// Max number of processes
    #[arg(long)]
    pub pids: Option<u64>,

    /// Wall clock timeout seconds (MVP: kills if exceeded)
    #[arg(long)]
    pub timeout_s: Option<u64>,
}

impl From<LimitsCli> for Limits {
    fn from(cli: LimitsCli) -> Self {
        Limits {
            cpu_percent: cli.cpu_percent,
            mem_mb: cli.mem_mb,
            pids: cli.pids,
            timeout_s: cli.timeout_s,
        }
    }
}