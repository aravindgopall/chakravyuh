use anyhow::Result;
use chakravyuh_mcp::{McpConfig, McpServer};
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "chakravyuh-mcp",
    about = "Chakravyuh MCP server - Claude Desktop integration"
)]
struct Args {
    /// Host to bind the MCP server to
    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    /// Port to bind the MCP server to
    #[arg(long, default_value_t = 3000)]
    port: u16,

    /// Host of the Chakravyuh daemon
    #[arg(long, default_value = "127.0.0.1")]
    daemon_host: String,

    /// Port of the Chakravyuh daemon
    #[arg(long, default_value_t = 9090)]
    daemon_port: u16,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let config = McpConfig::new(&args.host, args.port)
        .with_daemon_host(&args.daemon_host)
        .with_daemon_port(args.daemon_port);

    eprintln!("Starting Chakravyuh MCP Server");
    eprintln!("  MCP Server: {}:{}", args.host, args.port);
    eprintln!("  Daemon: {}:{}", args.daemon_host, args.daemon_port);

    let server = McpServer::new(config);
    server.run().await?;

    Ok(())
}
