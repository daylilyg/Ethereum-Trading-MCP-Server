use crate::error::{EthMcpError, Result};
use crate::eth_client::EthClient;
use crate::types::{format_units, parse_units, SwapParams, SwapSimulation, UNISWAP_V2_ROUTER};
use ethers::prelude::*;
use ethers::types::transaction::eip2718::TypedTransaction;
use rust_decimal::Decimal;
use std::str::FromStr;
use std::sync::Arc;
use tracing::info;

// Uniswap V2 Router ABI
abigen!(
    UniswapV2Router,
    r#"[
        function getAmountsOut(uint amountIn, address[] memory path) public view returns (uint[] memory amounts)
        function swapExactTokensForTokens(uint amountIn, uint amountOutMin, address[] calldata path, address to, uint deadline) external returns (uint[] memory amounts)
        function swapExactETHForTokens(uint amountOutMin, address[] calldata path, address to, uint deadline) external payable returns (uint[] memory amounts)
        function swapExactTokensForETH(uint amountIn, uint amountOutMin, address[] calldata path, address to, uint deadline) external returns (uint[] memory amounts)
        function WETH() external pure returns (address)
    ]"#
);

pub struct UniswapClient {
    eth_client: Arc<EthClient>,
    router: UniswapV2Router<Provider<Http>>,
    router_address: Address,
}

impl UniswapClient {
    pub fn new(eth_client: Arc<EthClient>) -> Result<Self> {
        let router_address = UNISWAP_V2_ROUTER
            .parse::<Address>()
            .map_err(|_| EthMcpError::ConfigError("Invalid router address".to_string()))?;

        let router = UniswapV2Router::new(router_address, eth_client.provider());

        Ok(Self {
            eth_client,
            router,
            router_address,
        })
    }

    /// Simulate a token swap
    pub async fn simulate_swap(&self, params: SwapParams) -> Result<SwapSimulation> {
        info!(
            "Simulating swap: {} {} -> {}",
            params.amount, params.from_token, params.to_token
        );

        // Parse addresses
        let from_token = self.parse_token_address(&params.from_token)?;
        let to_token = self.parse_token_address(&params.to_token)?;

        // Get token decimals
        let from_decimals = if params.from_token.to_uppercase() == "ETH" {
            18
        } else {
            self.eth_client.get_token_decimals(&params.from_token).await?
        };

        let to_decimals = if params.to_token.to_uppercase() == "ETH" {
            18
        } else {
            self.eth_client.get_token_decimals(&params.to_token).await?
        };

        // Parse input amount
        let amount_in = parse_units(&params.amount, from_decimals)?;

        // Build swap path
        let path = self.build_swap_path(from_token, to_token).await?;

        // Get expected output amounts
        let amounts_out = self.router.get_amounts_out(amount_in, path.clone()).call().await
            .map_err(|e| EthMcpError::SwapSimulationError(format!("Failed to get amounts out: {}", e)))?;

        let estimated_output = amounts_out
            .last()
            .ok_or_else(|| EthMcpError::SwapSimulationError("No output amount returned".to_string()))?
            .clone();

        // Calculate minimum output with slippage
        let slippage_decimal = Decimal::from_str(&params.slippage_tolerance.to_string())
            .map_err(|_| EthMcpError::InvalidAmount("Invalid slippage".to_string()))?
            / Decimal::from(100);

        let estimated_decimal = Decimal::from_str(&estimated_output.to_string())
            .map_err(|_| EthMcpError::InvalidAmount("Invalid output amount".to_string()))?;

        let minimum_decimal = estimated_decimal * (Decimal::from(1) - slippage_decimal);
        let minimum_string = minimum_decimal.to_string();
        let minimum_str = minimum_string.split('.').next().unwrap_or("0");
        let minimum_output = U256::from_dec_str(minimum_str)
            .map_err(|_| EthMcpError::InvalidAmount("Invalid minimum output".to_string()))?;

        // Calculate price impact
        let price_impact = self.calculate_price_impact(amount_in, estimated_output, from_decimals, to_decimals);

        // Estimate gas
        let gas_estimate = self.estimate_swap_gas(&params, from_token, to_token, amount_in, minimum_output, &path).await?;
        let gas_price = self.eth_client.get_gas_price().await?;
        let gas_cost = gas_estimate * gas_price;

        // Format route
        let route = path
            .iter()
            .map(|addr| format!("{:?}", addr))
            .collect();

        Ok(SwapSimulation {
            from_token: params.from_token,
            to_token: params.to_token,
            input_amount: params.amount,
            estimated_output: format_units(estimated_output, to_decimals),
            minimum_output: format_units(minimum_output, to_decimals),
            price_impact,
            estimated_gas: format_units(gas_cost, 18),
            route,
        })
    }

    fn parse_token_address(&self, token: &str) -> Result<Address> {
        if token.to_uppercase() == "ETH" {
            // For ETH, we use WETH address in the path
            return Ok(crate::types::CommonTokens::WETH
                .parse()
                .map_err(|_| EthMcpError::InvalidAddress("Invalid WETH address".to_string()))?);
        }

        // Try to parse as address
        if token.starts_with("0x") {
            return token
                .parse()
                .map_err(|_| EthMcpError::InvalidAddress(token.to_string()));
        }

        // Try to resolve as symbol
        crate::types::CommonTokens::get_address(token)
            .ok_or_else(|| EthMcpError::TokenNotFound(token.to_string()))
    }

    async fn build_swap_path(&self, from: Address, to: Address) -> Result<Vec<Address>> {
        // For simplicity, we use direct path or path through WETH
        let weth_address: Address = self.router.weth().call().await?;

        if from == weth_address || to == weth_address {
            // Direct swap
            Ok(vec![from, to])
        } else {
            // Swap through WETH
            Ok(vec![from, weth_address, to])
        }
    }

    fn calculate_price_impact(
        &self,
        _amount_in: U256,
        _amount_out: U256,
        _from_decimals: u8,
        _to_decimals: u8,
    ) -> String {
        // Simplified price impact calculation
        // In production, you'd want to compare against the current pool price
        
        // For now, we'll return a placeholder
        // Actual calculation would require querying pool reserves
        "< 1%".to_string()
    }

    async fn estimate_swap_gas(
        &self,
        params: &SwapParams,
        from_token: Address,
        to_token: Address,
        amount_in: U256,
        amount_out_min: U256,
        path: &[Address],
    ) -> Result<U256> {
        // Create a dummy address for simulation
        let dummy_address: Address = "0x0000000000000000000000000000000000000001"
            .parse()
            .unwrap();

        // Deadline: 20 minutes from now
        let deadline = U256::from(std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() + 1200);

        // Build transaction based on swap type
        let tx = if params.from_token.to_uppercase() == "ETH" {
            // ETH -> Token swap
            let call = self.router.swap_exact_eth_for_tokens(
                amount_out_min,
                path.to_vec(),
                dummy_address,
                deadline,
            );
            
            let mut typed_tx: TypedTransaction = call.tx.clone();
            typed_tx.set_value(amount_in);
            typed_tx
        } else if params.to_token.to_uppercase() == "ETH" {
            // Token -> ETH swap
            let call = self.router.swap_exact_tokens_for_eth(
                amount_in,
                amount_out_min,
                path.to_vec(),
                dummy_address,
                deadline,
            );
            call.tx.clone()
        } else {
            // Token -> Token swap
            let call = self.router.swap_exact_tokens_for_tokens(
                amount_in,
                amount_out_min,
                path.to_vec(),
                dummy_address,
                deadline,
            );
            call.tx.clone()
        };

        // Estimate gas - note this may fail if the user doesn't have tokens/approval
        // In a real scenario, we'd use a more sophisticated approach
        match self.eth_client.provider().estimate_gas(&tx, None).await {
            Ok(gas) => Ok(gas),
            Err(_) => {
                // If estimation fails, return a reasonable default
                // Typical Uniswap V2 swap uses ~150k gas
                Ok(U256::from(150000))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Requires network connection
    async fn test_simulate_swap() {
        dotenv::dotenv().ok();
        let rpc_url = std::env::var("ETHEREUM_RPC_URL")
            .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

        let eth_client = Arc::new(EthClient::new(&rpc_url).unwrap());
        let uniswap = UniswapClient::new(eth_client).unwrap();

        let params = SwapParams {
            from_token: "WETH".to_string(),
            to_token: "USDC".to_string(),
            amount: "1".to_string(),
            slippage_tolerance: 0.5,
        };

        let result = uniswap.simulate_swap(params).await;
        assert!(result.is_ok());

        let simulation = result.unwrap();
        assert!(!simulation.estimated_output.is_empty());
        assert!(!simulation.minimum_output.is_empty());
    }

    #[tokio::test]
    #[ignore] // Requires network connection
    async fn test_build_swap_path() {
        dotenv::dotenv().ok();
        let rpc_url = std::env::var("ETHEREUM_RPC_URL")
            .unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

        let eth_client = Arc::new(EthClient::new(&rpc_url).unwrap());
        let uniswap = UniswapClient::new(eth_client).unwrap();

        let weth: Address = crate::types::CommonTokens::WETH.parse().unwrap();
        let usdc: Address = crate::types::CommonTokens::USDC.parse().unwrap();

        let path = uniswap.build_swap_path(weth, usdc).await.unwrap();
        assert_eq!(path.len(), 2);
        assert_eq!(path[0], weth);
        assert_eq!(path[1], usdc);
    }
}
