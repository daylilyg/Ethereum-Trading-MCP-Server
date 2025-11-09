use ethers::types::{Address, U256};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceInfo {
    pub address: String,
    pub token: Option<String>,
    pub balance: String,
    pub decimals: u8,
    pub symbol: String,
    pub formatted_balance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenPrice {
    pub token: String,
    pub symbol: String,
    pub price_usd: String,
    pub price_eth: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapSimulation {
    pub from_token: String,
    pub to_token: String,
    pub input_amount: String,
    pub estimated_output: String,
    pub minimum_output: String,
    pub price_impact: String,
    pub estimated_gas: String,
    pub route: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapParams {
    pub from_token: String,
    pub to_token: String,
    pub amount: String,
    pub slippage_tolerance: f64, // Percentage, e.g., 0.5 for 0.5%
}

// Common token addresses on Ethereum mainnet
pub struct CommonTokens;

impl CommonTokens {
    pub const WETH: &'static str = "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2";
    pub const USDC: &'static str = "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48";
    pub const USDT: &'static str = "0xdac17f958d2ee523a2206206994597c13d831ec7";
    pub const DAI: &'static str = "0x6b175474e89094c44da98b954eedeac495271d0f";
    pub const WBTC: &'static str = "0x2260fac5e5542a773aa44fbcfedf7c193bc2c599";

    pub const WETH_SYMBOL: &'static str = "WETH";
    pub const USDC_SYMBOL: &'static str = "USDC";
    pub const USDT_SYMBOL: &'static str = "USDT";
    pub const DAI_SYMBOL: &'static str = "DAI";
    pub const WBTC_SYMBOL: &'static str = "WBTC";

    pub fn get_address(symbol: &str) -> Option<Address> {
        let addr_str = match symbol.to_uppercase().as_str() {
            Self::WETH_SYMBOL => Self::WETH,
            Self::USDC_SYMBOL => Self::USDC,
            Self::USDT_SYMBOL => Self::USDT,
            Self::DAI_SYMBOL => Self::DAI,
            Self::WBTC_SYMBOL => Self::WBTC,
            _ => return None,
        };
        Address::from_str(addr_str).ok()
    }

    pub fn get_symbol(address: &str) -> Option<&'static str> {
        match address.to_lowercase().as_str() {
            Self::WETH => Some(Self::WETH_SYMBOL),
            Self::USDC => Some(Self::USDC_SYMBOL),
            Self::USDT => Some(Self::USDT_SYMBOL),
            Self::DAI => Some(Self::DAI_SYMBOL),
            Self::WBTC => Some(Self::WBTC_SYMBOL),
            _ => None,
        }
    }
}

// Uniswap V2 Router address
pub const UNISWAP_V2_ROUTER: &str = "0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D";

// Helper to format U256 with decimals
pub fn format_units(value: U256, decimals: u8) -> String {
    let divisor = U256::from(10_u128.pow(decimals as u32));
    let integer_part = value / divisor;
    let remainder = value % divisor;
    
    if remainder.is_zero() {
        integer_part.to_string()
    } else {
        let remainder_str = format!("{:0width$}", remainder, width = decimals as usize);
        let remainder_trimmed = remainder_str.trim_end_matches('0');
        format!("{}.{}", integer_part, remainder_trimmed)
    }
}

// Helper to parse units with decimals
pub fn parse_units(value: &str, decimals: u8) -> crate::error::Result<U256> {
    let decimal = Decimal::from_str(value)
        .map_err(|_| crate::error::EthMcpError::InvalidAmount(value.to_string()))?;
    
    let multiplier = Decimal::from(10_u128.pow(decimals as u32));
    let result = decimal * multiplier;
    
    let result_str = result.to_string();
    let result_str = result_str.split('.').next().unwrap_or(&result_str);
    
    U256::from_dec_str(result_str)
        .map_err(|_| crate::error::EthMcpError::InvalidAmount(value.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_units() {
        // 1 ETH = 10^18 wei
        let one_eth = U256::from_dec_str("1000000000000000000").unwrap();
        assert_eq!(format_units(one_eth, 18), "1");

        // 0.5 ETH
        let half_eth = U256::from_dec_str("500000000000000000").unwrap();
        assert_eq!(format_units(half_eth, 18), "0.5");

        // 1000 USDC (6 decimals)
        let usdc = U256::from_dec_str("1000000000").unwrap();
        assert_eq!(format_units(usdc, 6), "1000");
    }

    #[test]
    fn test_parse_units() {
        let one_eth = parse_units("1", 18).unwrap();
        assert_eq!(one_eth, U256::from_dec_str("1000000000000000000").unwrap());

        let half_eth = parse_units("0.5", 18).unwrap();
        assert_eq!(half_eth, U256::from_dec_str("500000000000000000").unwrap());

        let usdc = parse_units("1000", 6).unwrap();
        assert_eq!(usdc, U256::from_dec_str("1000000000").unwrap());
    }

    #[test]
    fn test_common_tokens() {
        assert!(CommonTokens::get_address("WETH").is_some());
        assert!(CommonTokens::get_address("USDC").is_some());
        assert!(CommonTokens::get_address("INVALID").is_none());
        
        assert_eq!(CommonTokens::get_symbol(CommonTokens::WETH), Some("WETH"));
    }
}
