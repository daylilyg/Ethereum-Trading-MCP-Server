mod error;
mod eth_client;
mod mcp_server;
mod price_fetcher;
mod types;
mod uniswap;

use mcp_server::EthMcpServer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load environment variables from .env file
    dotenv::dotenv().ok();

    // Get RPC URL from environment
    let rpc_url = std::env::var("ETHEREUM_RPC_URL").unwrap_or_else(|_| {
        eprintln!("Warning: ETHEREUM_RPC_URL not set, using public endpoint");
        "https://eth.llamarpc.com".to_string()
    });

    tracing::info!("Connecting to Ethereum RPC: {}", rpc_url);

    // Create and run the MCP server
    let server = EthMcpServer::new(&rpc_url)?;
    server.run().await?;

    Ok(())
}
