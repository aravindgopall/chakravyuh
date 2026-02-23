mod cli;

use anyhow::{Context, Result};
use chakravyuh_core::Chakravyuh;
use clap::Parser;
use cli::{Cmd, RootArgs};

fn main() -> Result<()> {
    let args = RootArgs::parse();

    let cwd = std::env::current_dir().context("failed to get current directory")?;
    
    // Prefer --workspace over --root
    let root = args.workspace
        .or(args.root)
        .unwrap_or(cwd);

    let mut ab = Chakravyuh::open_or_create(&root)?;

    match args.cmd {
        Cmd::Init { json } => {
            ab.init()?;
            if json {
                println!("{{\"status\": \"initialized\", \"store\": \"{}\"}}", ab.dir().display());
            } else {
                println!("Initialized chakravyuh in {}", ab.dir().display());
            }
        }
        Cmd::Run { limits, cmd, json } => {
            ab.init()?; // idempotent
            if json {
                let output = ab.run_action_json(limits.into(), cmd)?;
                println!("{}", output);
            } else {
                ab.run_action(limits.into(), cmd)?;
            }
        }
        Cmd::Status { json } => {
            ab.init()?;
            if json {
                let output = ab.status_json()?;
                println!("{}", output);
            } else {
                ab.status()?;
            }
        }
        Cmd::Log { n, json } => {
            ab.init()?;
            if json {
                let output = ab.log_json(n)?;
                println!("{}", output);
            } else {
                ab.log(n)?;
            }
        }
        Cmd::Diff { snapshot, json } => {
            ab.init()?;
            if json {
                let output = ab.diff_json(snapshot.as_deref())?;
                println!("{}", output);
            } else {
                ab.diff(snapshot.as_deref())?;
            }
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
        Cmd::Head => {
            ab.init()?;
            let output = ab.head()?;
            println!("{}", output);
        }
        Cmd::Show { snapshot } => {
            ab.init()?;
            let output = ab.show(&snapshot)?;
            println!("{}", output);
        }
        Cmd::PendingDeletes => {
            ab.init()?;
            let output = ab.pending_deletes()?;
            println!("{}", output);
        }
    }

    Ok(())
}