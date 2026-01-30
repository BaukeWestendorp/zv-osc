use anyhow::Result;
use zv_osc::Client;
use zv_osc::config::Config;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging (optional, but useful for debugging).
    pretty_env_logger::init();

    // Create a default configuration.
    let config = Config::default();

    // Create and run the client.
    let mut client = Client::new(config);
    client.run().await?;

    Ok(())
}
