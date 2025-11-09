use crate::error::{EthMcpError, Result};
use crate::types::{format_units, BalanceInfo};
use ethers::prelude::*;
use ethers::types::transaction::eip2718::TypedTransaction;
use std::sync::Arc;
use tracing::info;

// ERC20 ABI for token interactions
abigen!(
    ERC20,
    r#"[
        function balanceOf(address account) external view returns (uint256)
        function decimals() external view returns (uint8)
        function symbol() external view returns (string)
        function name() external view returns (string)
        function totalSupply() external view returns (uint256)
        function allowance(address owner, address spender) external view returns (uint256)
        function approve(address spender, uint256 amount) external returns (bool)
        function transfer(address to, uint256 amount) external returns (bool)
    ]"#
);

pub struct EthClient {
    provider: Arc<Provider<Http>>,
}

impl EthClient {
    pub fn new(rpc_url: &str) -> Result<Self> {
        let provider = Provider::<Http>::try_from(rpc_url)
            .map_err(|e| EthMcpError::ConfigError(format!("Failed to connect to RPC: {}", e)))?;
        
        Ok(Self {
            provider: Arc::new(provider),
        })
    }

    pub fn provider(&self) -> Arc<Provider<Http>> {
        self.provider.clone()
    }

    /// Get ETH balance for an address
    pub async fn get_eth_balance(&self, address: &str) -> Result<BalanceInfo> {
        let addr = address.parse::<Address>()
            .map_err(|_| EthMcpError::InvalidAddress(address.to_string()))?;

        info!("Fetching ETH balance for {}", address);
        let balance = self.provider.get_balance(addr, None).await?;

        Ok(BalanceInfo {
            address: address.to_string(),
            token: None,
            balance: balance.to_string(),
            decimals: 18,
            symbol: "ETH".to_string(),
            formatted_balance: format_units(balance, 18),
        })
    }

    /// Get ERC20 token balance for an address
    pub async fn get_token_balance(
        &self,
        wallet_address: &str,
        token_address: &str,
    ) -> Result<BalanceInfo> {
        let wallet_addr = wallet_address.parse::<Address>()
            .map_err(|_| EthMcpError::InvalidAddress(wallet_address.to_string()))?;
        
        let token_addr = token_address.parse::<Address>()
            .map_err(|_| EthMcpError::InvalidAddress(token_address.to_string()))?;

        info!("Fetching token balance for {} at {}", wallet_address, token_address);

        let token = ERC20::new(token_addr, self.provider.clone());

        // Fetch token info sequentially to avoid lifetime issues
        let balance = token.balance_of(wallet_addr).call().await?;
        let decimals = token.decimals().call().await?;
        let symbol = token.symbol().call().await?;

        Ok(BalanceInfo {
            address: wallet_address.to_string(),
            token: Some(token_address.to_string()),
            balance: balance.to_string(),
            decimals,
            symbol,
            formatted_balance: format_units(balance, decimals),
        })
    }

    /// Get token decimals
    pub async fn get_token_decimals(&self, token_address: &str) -> Result<u8> {
        let token_addr = token_address.parse::<Address>()
            .map_err(|_| EthMcpError::InvalidAddress(token_address.to_string()))?;

        let token = ERC20::new(token_addr, self.provider.clone());
        let decimals = token.decimals().call().await?;

        Ok(decimals)
    }

    /// Get token symbol
    pub async fn get_token_symbol(&self, token_address: &str) -> Result<String> {
        let token_addr = token_address.parse::<Address>()
            .map_err(|_| EthMcpError::InvalidAddress(token_address.to_string()))?;

        let token = ERC20::new(token_addr, self.provider.clone());
        let symbol = token.symbol().call().await?;

        Ok(symbol)
    }

    /// Get current gas price
    pub async fn get_gas_price(&self) -> Result<U256> {
        let gas_price = self.provider.get_gas_price().await?;
        Ok(gas_price)
    }

    /// Estimate gas for a transaction
    pub async fn estimate_gas(&self, tx: &TypedTransaction) -> Result<U256> {
        let gas = self.provider.estimate_gas(tx, None).await?;
        Ok(gas)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Requires network connection
    async fn test_get_eth_balance() {
        dotenv::dotenv().ok();
        let rpc_url = std::env::var("ETHEREUM_RPC_URL")
            .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());
        
        let client = EthClient::new(&rpc_url).unwrap();
        
        // Vitalik's address
        let result = client.get_eth_balance("0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045").await;
        assert!(result.is_ok());
        
        let balance_info = result.unwrap();
        assert_eq!(balance_info.symbol, "ETH");
        assert_eq!(balance_info.decimals, 18);
    }

    #[tokio::test]
    #[ignore] // Requires network connection
    async fn test_get_token_balance() {
        dotenv::dotenv().ok();
        let rpc_url = std::env::var("ETHEREUM_RPC_URL")
            .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());
        
        let client = EthClient::new(&rpc_url).unwrap();
        
        // USDC token
        let usdc = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";
        let vitalik = "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045";
        
        let result = client.get_token_balance(vitalik, usdc).await;
        assert!(result.is_ok());
        
        let balance_info = result.unwrap();
        assert_eq!(balance_info.symbol, "USDC");
        assert_eq!(balance_info.decimals, 6);
    }
}
