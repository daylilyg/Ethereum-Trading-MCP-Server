use thiserror::Error;

#[derive(Error, Debug)]
pub enum EthMcpError {
    #[error("Ethereum RPC error: {0}")]
    RpcError(#[from] ethers::providers::ProviderError),

    #[error("Contract error: {0}")]
    ContractError(#[from] ethers::contract::ContractError<ethers::providers::Provider<ethers::providers::Http>>),

    #[error("Invalid address: {0}")]
    InvalidAddress(String),

    #[error("Invalid amount: {0}")]
    InvalidAmount(String),

    #[error("Token not found: {0}")]
    TokenNotFound(String),

    #[error("Price fetch failed: {0}")]
    PriceFetchError(String),

    #[error("Swap simulation failed: {0}")]
    SwapSimulationError(String),

    #[error("Insufficient liquidity")]
    InsufficientLiquidity,

    #[error("Slippage too high")]
    SlippageTooHigh,

    #[error("HTTP request error: {0}")]
    HttpError(#[from] reqwest::Error),

    #[error("JSON serialization error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Other error: {0}")]
    Other(#[from] anyhow::Error),
}

pub type Result<T> = std::result::Result<T, EthMcpError>;
