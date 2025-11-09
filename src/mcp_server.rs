use crate::error::Result;
use crate::eth_client::EthClient;
use crate::price_fetcher::PriceFetcher;
use crate::types::{SwapParams, CommonTokens};
use crate::uniswap::UniswapClient;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use std::sync::Arc;
use tracing::{info, error};

#[derive(Debug, Deserialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    id: Option<Value>,
    method: String,
    params: Option<Value>,
}

#[derive(Debug, Serialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonRpcError>,
}

#[derive(Debug, Serialize)]
struct JsonRpcError {
    code: i32,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<Value>,
}

#[derive(Debug, Serialize)]
struct ToolInfo {
    name: String,
    description: String,
    input_schema: Value,
}

pub struct EthMcpServer {
    eth_client: Arc<EthClient>,
    price_fetcher: Arc<PriceFetcher>,
    uniswap_client: Arc<UniswapClient>,
}

impl EthMcpServer {
    pub fn new(rpc_url: &str) -> Result<Self> {
        let eth_client = Arc::new(EthClient::new(rpc_url)?);
        let price_fetcher = Arc::new(PriceFetcher::new());
        let uniswap_client = Arc::new(UniswapClient::new(eth_client.clone())?);

        Ok(Self {
            eth_client,
            price_fetcher,
            uniswap_client,
        })
    }

    fn get_tools() -> Vec<ToolInfo> {
        vec![
            ToolInfo {
                name: "get_balance".to_string(),
                description: "Query ETH or ERC20 token balance for an address. If token_address is not provided, returns ETH balance.".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "address": {
                            "type": "string",
                            "description": "Wallet address to query (e.g., 0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb)"
                        },
                        "token_address": {
                            "type": "string",
                            "description": "Optional: ERC20 token contract address or symbol (e.g., USDC, 0xA0b8...)"
                        }
                    },
                    "required": ["address"]
                }),
            },
            ToolInfo {
                name: "get_token_price".to_string(),
                description: "Get current token price in USD and ETH. Supports common tokens: ETH, WETH, USDC, USDT, DAI, WBTC.".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "token": {
                            "type": "string",
                            "description": "Token symbol (e.g., ETH, USDC) or contract address"
                        }
                    },
                    "required": ["token"]
                }),
            },
            ToolInfo {
                name: "swap_tokens".to_string(),
                description: "Simulate a token swap on Uniswap V2. Returns estimated output, minimum output with slippage, and gas costs. The swap is NOT executed on-chain.".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "from_token": {
                            "type": "string",
                            "description": "Source token symbol or address (e.g., ETH, WETH, USDC)"
                        },
                        "to_token": {
                            "type": "string",
                            "description": "Target token symbol or address"
                        },
                        "amount": {
                            "type": "string",
                            "description": "Amount to swap (in human-readable format, e.g., '1.5')"
                        },
                        "slippage_tolerance": {
                            "type": "number",
                            "description": "Slippage tolerance as percentage (e.g., 0.5 for 0.5%)",
                            "default": 0.5
                        }
                    },
                    "required": ["from_token", "to_token", "amount"]
                }),
            },
        ]
    }

    async fn handle_request(&self, request: JsonRpcRequest) -> JsonRpcResponse {
        info!("Handling request: {}", request.method);

        match request.method.as_str() {
            "initialize" => {
                JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id: request.id,
                    result: Some(json!({
                        "protocolVersion": "2024-11-05",
                        "capabilities": {
                            "tools": {}
                        },
                        "serverInfo": {
                            "name": "ethereum-trading-server",
                            "version": "1.0.0"
                        }
                    })),
                    error: None,
                }
            }
            "tools/list" => {
                JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id: request.id,
                    result: Some(json!({
                        "tools": Self::get_tools()
                    })),
                    error: None,
                }
            }
            "tools/call" => {
                let params = request.params.unwrap_or(json!({}));
                let tool_name = params["name"].as_str().unwrap_or("");
                let arguments = params["arguments"].clone();

                match self.handle_tool_call(tool_name, arguments).await {
                    Ok(result) => JsonRpcResponse {
                        jsonrpc: "2.0".to_string(),
                        id: request.id,
                        result: Some(json!({
                            "content": [{
                                "type": "text",
                                "text": serde_json::to_string_pretty(&result).unwrap_or_default()
                            }]
                        })),
                        error: None,
                    },
                    Err(e) => JsonRpcResponse {
                        jsonrpc: "2.0".to_string(),
                        id: request.id,
                        result: None,
                        error: Some(JsonRpcError {
                            code: -32000,
                            message: format!("Tool execution failed: {}", e),
                            data: None,
                        }),
                    },
                }
            }
            _ => JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: None,
                error: Some(JsonRpcError {
                    code: -32601,
                    message: "Method not found".to_string(),
                    data: None,
                }),
            },
        }
    }

    async fn handle_tool_call(&self, name: &str, arguments: Value) -> Result<Value> {
        info!("Handling tool call: {}", name);

        match name {
            "get_balance" => self.handle_get_balance(arguments).await,
            "get_token_price" => self.handle_get_token_price(arguments).await,
            "swap_tokens" => self.handle_swap_tokens(arguments).await,
            _ => {
                error!("Unknown tool: {}", name);
                Ok(json!({
                    "error": format!("Unknown tool: {}", name)
                }))
            }
        }
    }

    async fn handle_get_balance(&self, arguments: Value) -> Result<Value> {
        let address = arguments["address"]
            .as_str()
            .ok_or_else(|| crate::error::EthMcpError::InvalidAddress("Missing address".to_string()))?;

        let balance_info = if let Some(token) = arguments["token_address"].as_str() {
            // Resolve symbol to address if needed
            let token_address = if token.starts_with("0x") {
                token.to_string()
            } else if let Some(addr) = CommonTokens::get_address(token) {
                format!("{:?}", addr)
            } else {
                token.to_string()
            };

            self.eth_client
                .get_token_balance(address, &token_address)
                .await?
        } else {
            self.eth_client.get_eth_balance(address).await?
        };

        Ok(serde_json::to_value(balance_info)?)
    }

    async fn handle_get_token_price(&self, arguments: Value) -> Result<Value> {
        let token = arguments["token"]
            .as_str()
            .ok_or_else(|| crate::error::EthMcpError::TokenNotFound("Missing token".to_string()))?;

        let price = self.price_fetcher.get_token_price(token).await?;

        Ok(serde_json::to_value(price)?)
    }

    async fn handle_swap_tokens(&self, arguments: Value) -> Result<Value> {
        let from_token = arguments["from_token"]
            .as_str()
            .ok_or_else(|| crate::error::EthMcpError::InvalidAddress("Missing from_token".to_string()))?
            .to_string();

        let to_token = arguments["to_token"]
            .as_str()
            .ok_or_else(|| crate::error::EthMcpError::InvalidAddress("Missing to_token".to_string()))?
            .to_string();

        let amount = arguments["amount"]
            .as_str()
            .ok_or_else(|| crate::error::EthMcpError::InvalidAmount("Missing amount".to_string()))?
            .to_string();

        let slippage_tolerance = arguments["slippage_tolerance"]
            .as_f64()
            .unwrap_or(0.5);

        let params = SwapParams {
            from_token,
            to_token,
            amount,
            slippage_tolerance,
        };

        let simulation = self.uniswap_client.simulate_swap(params).await?;

        Ok(serde_json::to_value(simulation)?)
    }

    pub async fn run(self) -> Result<()> {
        info!("Starting Ethereum MCP server...");
        info!("MCP server is ready and listening for requests on stdin/stdout");

        let stdin = io::stdin();
        let mut stdout = io::stdout();
        
        for line in stdin.lock().lines() {
            let line = line.map_err(|e| {
                crate::error::EthMcpError::Other(anyhow::anyhow!("Failed to read line: {}", e))
            })?;

            if line.trim().is_empty() {
                continue;
            }

            let request: JsonRpcRequest = match serde_json::from_str(&line) {
                Ok(req) => req,
                Err(e) => {
                    error!("Failed to parse request: {}", e);
                    let error_response = JsonRpcResponse {
                        jsonrpc: "2.0".to_string(),
                        id: None,
                        result: None,
                        error: Some(JsonRpcError {
                            code: -32700,
                            message: "Parse error".to_string(),
                            data: Some(json!(e.to_string())),
                        }),
                    };
                    let response_json = serde_json::to_string(&error_response)?;
                    writeln!(stdout, "{}", response_json)?;
                    stdout.flush()?;
                    continue;
                }
            };

            let response = self.handle_request(request).await;
            let response_json = serde_json::to_string(&response)?;
            writeln!(stdout, "{}", response_json)?;
            stdout.flush()?;
        }

        Ok(())
    }
}
