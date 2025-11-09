use crate::error::{EthMcpError, Result};
use crate::types::{CommonTokens, TokenPrice};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use tracing::info;

#[derive(Debug, Deserialize)]
struct CoinGeckoPriceResponse {
    #[serde(flatten)]
    prices: HashMap<String, TokenPriceData>,
}

#[derive(Debug, Deserialize)]
struct TokenPriceData {
    usd: f64,
    eth: Option<f64>,
}

pub struct PriceFetcher {
    client: Client,
}

impl PriceFetcher {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    /// Get token price from CoinGecko API (free, no API key required)
    pub async fn get_token_price(&self, token_address_or_symbol: &str) -> Result<TokenPrice> {
        info!("Fetching price for {}", token_address_or_symbol);

        // Try to map common symbols to addresses
        let (address, symbol) = if token_address_or_symbol.starts_with("0x") {
            let sym = CommonTokens::get_symbol(token_address_or_symbol)
                .unwrap_or("UNKNOWN")
                .to_string();
            (token_address_or_symbol.to_lowercase(), sym)
        } else {
            // It's a symbol, try to get the address
            let addr = CommonTokens::get_address(token_address_or_symbol)
                .map(|a| format!("{:?}", a).to_lowercase())
                .ok_or_else(|| {
                    EthMcpError::TokenNotFound(format!(
                        "Token {} not found in common tokens list. Please provide contract address.",
                        token_address_or_symbol
                    ))
                })?;
            (addr, token_address_or_symbol.to_uppercase())
        };

        // Map to CoinGecko IDs
        let coingecko_id = self.get_coingecko_id(&symbol)?;

        // Fetch price from CoinGecko
        let url = format!(
            "https://api.coingecko.com/api/v3/simple/price?ids={}&vs_currencies=usd,eth",
            coingecko_id
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| EthMcpError::PriceFetchError(format!("HTTP request failed: {}", e)))?;

        if !response.status().is_success() {
            return Err(EthMcpError::PriceFetchError(format!(
                "CoinGecko API returned status: {}",
                response.status()
            )));
        }

        let price_data: HashMap<String, TokenPriceData> = response
            .json()
            .await
            .map_err(|e| EthMcpError::PriceFetchError(format!("Failed to parse response: {}", e)))?;

        let token_data = price_data
            .get(&coingecko_id)
            .ok_or_else(|| EthMcpError::PriceFetchError("No price data found".to_string()))?;

        Ok(TokenPrice {
            token: address,
            symbol,
            price_usd: token_data.usd.to_string(),
            price_eth: token_data.eth.map(|p| p.to_string()),
        })
    }

    fn get_coingecko_id(&self, symbol: &str) -> Result<String> {
        let id = match symbol.to_uppercase().as_str() {
            "ETH" | "WETH" => "ethereum",
            "USDC" => "usd-coin",
            "USDT" => "tether",
            "DAI" => "dai",
            "WBTC" => "wrapped-bitcoin",
            _ => {
                return Err(EthMcpError::TokenNotFound(format!(
                    "CoinGecko ID not found for symbol {}. Supported tokens: ETH, WETH, USDC, USDT, DAI, WBTC",
                    symbol
                )))
            }
        };
        Ok(id.to_string())
    }

    /// Get multiple token prices at once
    pub async fn get_multiple_prices(
        &self,
        symbols: &[&str],
    ) -> Result<Vec<TokenPrice>> {
        let mut prices = Vec::new();
        for symbol in symbols {
            match self.get_token_price(symbol).await {
                Ok(price) => prices.push(price),
                Err(e) => {
                    tracing::warn!("Failed to fetch price for {}: {}", symbol, e);
                }
            }
        }
        Ok(prices)
    }
}

impl Default for PriceFetcher {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Requires network connection
    async fn test_get_token_price_by_symbol() {
        let fetcher = PriceFetcher::new();
        let result = fetcher.get_token_price("WETH").await;
        assert!(result.is_ok());
        
        let price = result.unwrap();
        assert_eq!(price.symbol, "WETH");
        assert!(!price.price_usd.is_empty());
    }

    #[tokio::test]
    #[ignore] // Requires network connection
    async fn test_get_token_price_by_address() {
        let fetcher = PriceFetcher::new();
        // USDC address
        let result = fetcher.get_token_price("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48").await;
        assert!(result.is_ok());
        
        let price = result.unwrap();
        assert_eq!(price.symbol, "USDC");
        assert!(!price.price_usd.is_empty());
    }

    #[tokio::test]
    #[ignore] // Requires network connection
    async fn test_get_multiple_prices() {
        let fetcher = PriceFetcher::new();
        let result = fetcher.get_multiple_prices(&["ETH", "USDC", "DAI"]).await;
        assert!(result.is_ok());
        
        let prices = result.unwrap();
        assert_eq!(prices.len(), 3);
    }

    #[tokio::test]
    async fn test_unknown_token() {
        let fetcher = PriceFetcher::new();
        let result = fetcher.get_token_price("UNKNOWN").await;
        assert!(result.is_err());
    }
}
