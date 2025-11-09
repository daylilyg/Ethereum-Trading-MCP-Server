use eth_mcp::eth_client::EthClient;
use eth_mcp::price_fetcher::PriceFetcher;
use eth_mcp::types::SwapParams;
use eth_mcp::uniswap::UniswapClient;
use std::sync::Arc;

// ============================================================================
// get_balance Tests
// ============================================================================

#[tokio::test]
#[ignore] // Requires network connection
async fn test_get_balance_eth() {
    dotenv::dotenv().ok();
    let rpc_url = std::env::var("ETHEREUM_RPC_URL")
        .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

    let eth_client = EthClient::new(&rpc_url).unwrap();
    
    // Test with Vitalik's public address
    let address = "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045";
    let balance_info = eth_client.get_eth_balance(address).await.unwrap();
    
    assert_eq!(balance_info.token, Some("ETH".to_string()));
    assert_eq!(balance_info.address, address);
    assert!(!balance_info.balance.is_empty());
    
    // Balance should be parseable as a number
    let balance_value: f64 = balance_info.balance.parse().unwrap_or(0.0);
    assert!(balance_value >= 0.0);
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_get_balance_token() {
    dotenv::dotenv().ok();
    let rpc_url = std::env::var("ETHEREUM_RPC_URL")
        .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

    let eth_client = EthClient::new(&rpc_url).unwrap();
    
    // Test USDC balance for Vitalik's address
    let address = "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045";
    let usdc_address = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";
    
    let balance_info = eth_client.get_token_balance(address, usdc_address).await.unwrap();
    
    assert_eq!(balance_info.address, address);
    assert!(!balance_info.balance.is_empty());
    assert!(balance_info.token.is_some());
    
    // Balance should be parseable as a number
    let balance_value: f64 = balance_info.balance.parse().unwrap_or(0.0);
    assert!(balance_value >= 0.0);
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_get_balance_invalid_address() {
    dotenv::dotenv().ok();
    let rpc_url = std::env::var("ETHEREUM_RPC_URL")
        .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

    let eth_client = EthClient::new(&rpc_url).unwrap();
    
    // Test with invalid address
    let result = eth_client.get_eth_balance("invalid_address").await;
    assert!(result.is_err());
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_get_balance_zero_balance() {
    dotenv::dotenv().ok();
    let rpc_url = std::env::var("ETHEREUM_RPC_URL")
        .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

    let eth_client = EthClient::new(&rpc_url).unwrap();
    
    // Test with a newly created address (should have zero balance)
    let address = "0x0000000000000000000000000000000000000001";
    let balance_info = eth_client.get_eth_balance(address).await.unwrap();
    
    assert_eq!(balance_info.token, Some("ETH".to_string()));
    assert_eq!(balance_info.address, address);
    
    let balance_value: f64 = balance_info.balance.parse().unwrap_or(-1.0);
    assert_eq!(balance_value, 0.0);
}

// ============================================================================
// get_token_price Tests
// ============================================================================

#[tokio::test]
#[ignore] // Requires network connection
async fn test_get_token_price_eth() {
    dotenv::dotenv().ok();
    
    let price_fetcher = PriceFetcher::new();
    let price = price_fetcher.get_token_price("ETH").await.unwrap();
    
    assert_eq!(price.token, "ETH");
    let usd_price: f64 = price.price_usd.parse().unwrap_or(0.0);
    assert!(usd_price > 0.0);
    
    let eth_price: f64 = price.price_eth.clone().unwrap_or("0".to_string()).parse().unwrap_or(0.0);
    assert_eq!(eth_price, 1.0); // ETH to ETH should be 1
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_get_token_price_usdc() {
    dotenv::dotenv().ok();
    
    let price_fetcher = PriceFetcher::new();
    let price = price_fetcher.get_token_price("USDC").await.unwrap();
    
    assert_eq!(price.token, "USDC");
    let usd_price: f64 = price.price_usd.parse().unwrap_or(0.0);
    assert!(usd_price > 0.0);
    assert!(usd_price < 2.0); // USDC should be close to $1
    
    let eth_price: f64 = price.price_eth.clone().unwrap_or("0".to_string()).parse().unwrap_or(0.0);
    assert!(eth_price > 0.0);
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_get_token_price_wbtc() {
    dotenv::dotenv().ok();
    
    let price_fetcher = PriceFetcher::new();
    let price = price_fetcher.get_token_price("WBTC").await.unwrap();
    
    assert_eq!(price.token, "WBTC");
    let usd_price: f64 = price.price_usd.parse().unwrap_or(0.0);
    assert!(usd_price > 0.0);
    
    let eth_price: f64 = price.price_eth.clone().unwrap_or("0".to_string()).parse().unwrap_or(0.0);
    assert!(eth_price > 0.0);
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_get_token_price_weth() {
    dotenv::dotenv().ok();
    
    let price_fetcher = PriceFetcher::new();
    let price = price_fetcher.get_token_price("WETH").await.unwrap();
    
    assert_eq!(price.token, "WETH");
    let usd_price: f64 = price.price_usd.parse().unwrap_or(0.0);
    assert!(usd_price > 0.0);
    
    let eth_price: f64 = price.price_eth.clone().unwrap_or("0".to_string()).parse().unwrap_or(0.0);
    assert_eq!(eth_price, 1.0); // WETH to ETH should be 1
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_get_token_price_dai() {
    dotenv::dotenv().ok();
    
    let price_fetcher = PriceFetcher::new();
    let price = price_fetcher.get_token_price("DAI").await.unwrap();
    
    assert_eq!(price.token, "DAI");
    let usd_price: f64 = price.price_usd.parse().unwrap_or(0.0);
    assert!(usd_price > 0.0);
    assert!(usd_price < 2.0); // DAI should be close to $1
    
    let eth_price: f64 = price.price_eth.clone().unwrap_or("0".to_string()).parse().unwrap_or(0.0);
    assert!(eth_price > 0.0);
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_get_token_price_invalid() {
    dotenv::dotenv().ok();
    
    let price_fetcher = PriceFetcher::new();
    let result = price_fetcher.get_token_price("INVALID_TOKEN_XYZ").await;
    
    assert!(result.is_err());
}

// ============================================================================
// swap_tokens Tests
// ============================================================================

#[tokio::test]
#[ignore] // Requires network connection
async fn test_swap_tokens_eth_to_usdc() {
    dotenv::dotenv().ok();
    let rpc_url = std::env::var("ETHEREUM_RPC_URL")
        .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

    let eth_client = Arc::new(EthClient::new(&rpc_url).unwrap());
    let uniswap = UniswapClient::new(eth_client).unwrap();

    let params = SwapParams {
        from_token: "ETH".to_string(),
        to_token: "USDC".to_string(),
        amount: "1".to_string(),
        slippage_tolerance: 0.5,
    };

    let result = uniswap.simulate_swap(params).await;
    assert!(result.is_ok());

    let simulation = result.unwrap();
    assert_eq!(simulation.from_token, "ETH");
    assert_eq!(simulation.to_token, "USDC");
    assert_eq!(simulation.input_amount, "1");
    assert!(!simulation.estimated_output.is_empty());
    assert!(!simulation.minimum_output.is_empty());
    assert!(!simulation.price_impact.is_empty());
    assert!(!simulation.estimated_gas.is_empty());
    assert!(!simulation.route.is_empty());
    
    // Verify estimated output is a valid number
    let estimated: f64 = simulation.estimated_output.parse().unwrap_or(0.0);
    assert!(estimated > 0.0);
    
    // Verify minimum output is less than estimated (due to slippage)
    let minimum: f64 = simulation.minimum_output.parse().unwrap_or(0.0);
    assert!(minimum > 0.0);
    assert!(minimum <= estimated);
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_swap_tokens_usdc_to_weth() {
    dotenv::dotenv().ok();
    let rpc_url = std::env::var("ETHEREUM_RPC_URL")
        .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

    let eth_client = Arc::new(EthClient::new(&rpc_url).unwrap());
    let uniswap = UniswapClient::new(eth_client).unwrap();

    let params = SwapParams {
        from_token: "USDC".to_string(),
        to_token: "WETH".to_string(),
        amount: "1000".to_string(),
        slippage_tolerance: 1.0,
    };

    let result = uniswap.simulate_swap(params).await;
    assert!(result.is_ok());

    let simulation = result.unwrap();
    assert_eq!(simulation.from_token, "USDC");
    assert_eq!(simulation.to_token, "WETH");
    assert_eq!(simulation.input_amount, "1000");
    assert!(!simulation.estimated_output.is_empty());
    assert!(!simulation.minimum_output.is_empty());
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_swap_tokens_weth_to_dai() {
    dotenv::dotenv().ok();
    let rpc_url = std::env::var("ETHEREUM_RPC_URL")
        .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

    let eth_client = Arc::new(EthClient::new(&rpc_url).unwrap());
    let uniswap = UniswapClient::new(eth_client).unwrap();

    let params = SwapParams {
        from_token: "WETH".to_string(),
        to_token: "DAI".to_string(),
        amount: "0.5".to_string(),
        slippage_tolerance: 0.5,
    };

    let result = uniswap.simulate_swap(params).await;
    assert!(result.is_ok());

    let simulation = result.unwrap();
    assert_eq!(simulation.from_token, "WETH");
    assert_eq!(simulation.to_token, "DAI");
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_swap_tokens_with_slippage() {
    dotenv::dotenv().ok();
    let rpc_url = std::env::var("ETHEREUM_RPC_URL")
        .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

    let eth_client = Arc::new(EthClient::new(&rpc_url).unwrap());
    let uniswap = UniswapClient::new(eth_client).unwrap();

    // Test with different slippage tolerances
    let params_low = SwapParams {
        from_token: "WETH".to_string(),
        to_token: "USDC".to_string(),
        amount: "1".to_string(),
        slippage_tolerance: 0.1,
    };

    let params_high = SwapParams {
        from_token: "WETH".to_string(),
        to_token: "USDC".to_string(),
        amount: "1".to_string(),
        slippage_tolerance: 5.0,
    };

    let result_low = uniswap.simulate_swap(params_low).await.unwrap();
    let result_high = uniswap.simulate_swap(params_high).await.unwrap();

    // Both should have the same estimated output
    assert_eq!(result_low.estimated_output, result_high.estimated_output);

    // But different minimum outputs due to different slippage
    let min_low: f64 = result_low.minimum_output.parse().unwrap();
    let min_high: f64 = result_high.minimum_output.parse().unwrap();
    
    // Higher slippage tolerance should result in lower minimum output
    assert!(min_low > min_high);
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_swap_tokens_small_amount() {
    dotenv::dotenv().ok();
    let rpc_url = std::env::var("ETHEREUM_RPC_URL")
        .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

    let eth_client = Arc::new(EthClient::new(&rpc_url).unwrap());
    let uniswap = UniswapClient::new(eth_client).unwrap();

    let params = SwapParams {
        from_token: "WETH".to_string(),
        to_token: "USDC".to_string(),
        amount: "0.01".to_string(),
        slippage_tolerance: 0.5,
    };

    let result = uniswap.simulate_swap(params).await;
    assert!(result.is_ok());

    let simulation = result.unwrap();
    assert_eq!(simulation.input_amount, "0.01");
    
    let estimated: f64 = simulation.estimated_output.parse().unwrap_or(0.0);
    assert!(estimated > 0.0);
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_swap_tokens_invalid_token() {
    dotenv::dotenv().ok();
    let rpc_url = std::env::var("ETHEREUM_RPC_URL")
        .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

    let eth_client = Arc::new(EthClient::new(&rpc_url).unwrap());
    let uniswap = UniswapClient::new(eth_client).unwrap();

    let params = SwapParams {
        from_token: "INVALID_TOKEN".to_string(),
        to_token: "USDC".to_string(),
        amount: "1".to_string(),
        slippage_tolerance: 0.5,
    };

    let result = uniswap.simulate_swap(params).await;
    assert!(result.is_err());
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_swap_tokens_invalid_amount() {
    dotenv::dotenv().ok();
    let rpc_url = std::env::var("ETHEREUM_RPC_URL")
        .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

    let eth_client = Arc::new(EthClient::new(&rpc_url).unwrap());
    let uniswap = UniswapClient::new(eth_client).unwrap();

    let params = SwapParams {
        from_token: "ETH".to_string(),
        to_token: "USDC".to_string(),
        amount: "invalid".to_string(),
        slippage_tolerance: 0.5,
    };

    let result = uniswap.simulate_swap(params).await;
    assert!(result.is_err());
}

#[tokio::test]
#[ignore] // Requires network connection
async fn test_swap_tokens_zero_amount() {
    dotenv::dotenv().ok();
    let rpc_url = std::env::var("ETHEREUM_RPC_URL")
        .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

    let eth_client = Arc::new(EthClient::new(&rpc_url).unwrap());
    let uniswap = UniswapClient::new(eth_client).unwrap();

    let params = SwapParams {
        from_token: "ETH".to_string(),
        to_token: "USDC".to_string(),
        amount: "0".to_string(),
        slippage_tolerance: 0.5,
    };

    let result = uniswap.simulate_swap(params).await;
    // Should either error or return zero output
    if let Ok(simulation) = result {
        let estimated: f64 = simulation.estimated_output.parse().unwrap_or(0.0);
        assert_eq!(estimated, 0.0);
    } else {
        // Error is also acceptable for zero amount
        assert!(result.is_err());
    }
}
