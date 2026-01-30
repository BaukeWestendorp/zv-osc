use std::{fs, net::SocketAddr, path::PathBuf};

use anyhow::{Context, Result};
use clap::Parser;
use zeevonk::ident::Identifier;

use zv_osc::config::Config;

/// Command-line arguments for the zv-osc application.
#[derive(Parser)]
#[command(name = "zv-osc", about = "An OSC controller client for Zeevonk", author, version)]
struct Args {
    /// Path to the configuration JSON file.
    #[arg(short = 'c', long = "config", help = "Path to a JSON config file. Any ")]
    config_path: Option<PathBuf>,

    /// Client ID.
    #[arg(long = "cid", help = "Client ID")]
    client_id: Option<Identifier>,

    /// Zeevonk WebSocket URL.
    #[arg(long = "zv-url", help = "Zeevonk WebSocket URL")]
    zeevonk_url: Option<String>,

    /// OSC host.
    #[arg(long = "osc-host", help = "OSC host to send to")]
    osc_host: Option<SocketAddr>,

    /// OSC receive port.
    #[arg(long = "osc-recv-port", help = "OSC receive port")]
    osc_receive_port: Option<u16>,
}

/// Entry point for the zv-osc application.
///
/// Initializes logging, parses command-line arguments, loads configuration,
/// and starts the OSC client.
#[tokio::main]
async fn main() -> Result<()> {
    pretty_env_logger::init();

    let args = Args::parse();

    let mut config: Config = match args.config_path {
        Some(path) => {
            let config_file = fs::File::open(path).context("failed to open config file")?;
            serde_json::from_reader(config_file).context("failed to deserialize config file")?
        }
        None => Config::default(),
    };

    // Override config fields with CLI arguments if provided
    if let Some(client_id) = args.client_id {
        config.client.id = client_id.clone();
    }
    if let Some(zeevonk_url) = args.zeevonk_url {
        config.zeevonk.url = zeevonk_url.clone();
    }
    if let Some(osc_host) = args.osc_host {
        config.osc.host = osc_host;
    }
    if let Some(osc_receive_port) = args.osc_receive_port {
        config.osc.receive_port = osc_receive_port;
    }

    zv_osc::client::Client::new(config).run().await?;

    Ok(())
}
