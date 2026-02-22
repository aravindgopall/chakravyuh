mod cli;
mod server;
mod tests;

use anyhow::Result;
use clap::Parser;
use cli::DaemonArgs;

#[tokio::main]
async fn main() -> Result<()> {
    let args = DaemonArgs::parse();

    eprintln!(
        "Starting chakravyuhd on {}:{}",
        args.host, args.port
    );

    server::run_server(&args.host, args.port, &args.root).await?;

    Ok(())
}
