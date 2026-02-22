mod cli;
mod cgroup;
mod fs;
mod store;

use anyhow::{Context, Result};
use clap::Parser;
use cli::{Cmd, RootArgs};
use store::AgentBox;

fn main() -> Result<()> {
    let args = RootArgs::parse();

    let cwd = std::env::current_dir().context("failed to get current directory")?;
    let root = args.root.unwrap_or(cwd);

    let mut ab = AgentBox::open_or_create(&root)?;

    match args.cmd {
        Cmd::Init => {
            ab.init()?;
            println!("Initialized agentbox in {}", ab.dir().display());
        }
        Cmd::Run { limits, cmd } => {
            ab.init()?; // idempotent
            ab.run_action(limits, cmd)?;
        }
        Cmd::Status => {
            ab.init()?;
            ab.status()?;
        }
        Cmd::Log { n } => {
            ab.init()?;
            ab.log(n)?;
        }
        Cmd::Diff { snapshot } => {
            ab.init()?;
            ab.diff(snapshot.as_deref())?;
        }
        Cmd::Checkout { snapshot } => {
            ab.init()?;
            ab.checkout(&snapshot)?;
        }
        Cmd::Restore { path } => {
            ab.init()?;
            ab.restore_path(&path)?;
        }
        Cmd::ApproveDelete { path } => {
            ab.init()?;
            ab.approve_delete(&path)?;
        }
        Cmd::Gc => {
            ab.init()?;
            ab.gc()?;
        }
    }

    Ok(())
}