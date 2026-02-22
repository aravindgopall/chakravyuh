use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "chakravyuhd",
    about = "Chakravyuh daemon service - run chakravyuh operations as a background service"
)]
pub struct DaemonArgs {
    /// Host to bind to (default: localhost)
    #[arg(long, default_value = "127.0.0.1")]
    pub host: String,

    /// Port to bind to (default: 9090)
    #[arg(long, default_value_t = 9090)]
    pub port: u16,

    /// Workspace root directory (default: current directory)
    #[arg(long)]
    pub root: Option<PathBuf>,
}
