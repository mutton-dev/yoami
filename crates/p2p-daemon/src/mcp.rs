use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

#[derive(Debug, Serialize, Deserialize)]
pub struct McpRequest {
    pub jsonrpc: String,
    pub method: String,
    #[serde(default)]
    pub params: serde_json::Value,
    pub id: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct McpResponse {
    pub jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<McpError>,
    pub id: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpError {
    pub code: i64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpTool {
    pub name: &'static str,
    pub description: &'static str,
}

pub const TOOLS: &[McpTool] = &[
    McpTool {
        name: "p2p_status",
        description: "Get daemon status",
    },
    McpTool {
        name: "p2p_send",
        description: "Send a P2P message",
    },
    McpTool {
        name: "p2p_recv",
        description: "Receive next message",
    },
    McpTool {
        name: "p2p_peer_list",
        description: "List approved peers",
    },
    McpTool {
        name: "p2p_channel_send",
        description: "Send to a gossipsub channel",
    },
    McpTool {
        name: "p2p_file_offer",
        description: "Offer a file to a peer",
    },
];

pub async fn run_mcp_server() -> anyhow::Result<()> {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();
    let mut lines = BufReader::new(stdin).lines();
    let mut out = stdout;

    while let Some(line) = lines.next_line().await? {
        if line.trim().is_empty() {
            continue;
        }
        let req: McpRequest = serde_json::from_str(&line)?;
        let resp = dispatch_request(req).await;
        let mut json = serde_json::to_string(&resp)?;
        json.push('\n');
        out.write_all(json.as_bytes()).await?;
        out.flush().await?;
    }
    Ok(())
}

async fn dispatch_request(req: McpRequest) -> McpResponse {
    let id = req.id.clone().unwrap_or(serde_json::Value::Null);
    match req.method.as_str() {
        "initialize" => McpResponse {
            jsonrpc: "2.0".into(),
            result: Some(serde_json::json!({
                "protocolVersion": "2024-11-05",
                "serverInfo": {"name": "yoami", "version": "0.2.0"},
                "capabilities": {"tools": {}}
            })),
            error: None,
            id,
        },
        "tools/list" => {
            let tools: Vec<serde_json::Value> = TOOLS
                .iter()
                .map(|t| {
                    serde_json::json!({
                        "name": t.name,
                        "description": t.description,
                        "inputSchema": {"type": "object"}
                    })
                })
                .collect();
            McpResponse {
                jsonrpc: "2.0".into(),
                result: Some(serde_json::json!({"tools": tools})),
                error: None,
                id,
            }
        }
        "tools/call" => {
            let name = req
                .params
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");
            McpResponse {
                jsonrpc: "2.0".into(),
                result: Some(serde_json::json!({
                    "content": [{"type": "text", "text": format!("stub: {} called", name)}]
                })),
                error: None,
                id,
            }
        }
        _ => McpResponse {
            jsonrpc: "2.0".into(),
            result: None,
            error: Some(McpError {
                code: -32601,
                message: "Method not found".into(),
            }),
            id,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initialize_response_format() {
        let resp = McpResponse {
            jsonrpc: "2.0".into(),
            result: Some(serde_json::json!({"protocolVersion": "2024-11-05"})),
            error: None,
            id: serde_json::json!(1),
        };
        let s = serde_json::to_string(&resp).unwrap();
        assert!(s.contains("2024-11-05"));
        assert!(!s.contains("error"));
    }

    #[test]
    fn test_tools_list_has_six_tools() {
        assert_eq!(TOOLS.len(), 6);
        let names: Vec<&str> = TOOLS.iter().map(|t| t.name).collect();
        assert!(names.contains(&"p2p_status"));
        assert!(names.contains(&"p2p_send"));
        assert!(names.contains(&"p2p_recv"));
        assert!(names.contains(&"p2p_peer_list"));
        assert!(names.contains(&"p2p_channel_send"));
        assert!(names.contains(&"p2p_file_offer"));
    }

    #[tokio::test]
    async fn test_unknown_method_returns_error() {
        let req = McpRequest {
            jsonrpc: "2.0".into(),
            method: "nonexistent/method".into(),
            params: serde_json::Value::Null,
            id: Some(serde_json::json!(42)),
        };
        let resp = dispatch_request(req).await;
        assert!(resp.result.is_none());
        let err = resp.error.unwrap();
        assert_eq!(err.code, -32601);
        assert_eq!(resp.id, serde_json::json!(42));
    }

    #[test]
    fn test_mcp_request_deserializes() {
        let json = r#"{"jsonrpc":"2.0","method":"tools/list","params":{},"id":1}"#;
        let req: McpRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.method, "tools/list");
        assert_eq!(req.id, Some(serde_json::json!(1)));
    }

    #[tokio::test]
    async fn test_initialize_dispatch() {
        let req = McpRequest {
            jsonrpc: "2.0".into(),
            method: "initialize".into(),
            params: serde_json::json!({"protocolVersion": "2024-11-05", "clientInfo": {}}),
            id: Some(serde_json::json!(1)),
        };
        let resp = dispatch_request(req).await;
        assert!(resp.error.is_none());
        let result = resp.result.unwrap();
        assert_eq!(result["protocolVersion"], "2024-11-05");
        assert_eq!(result["serverInfo"]["name"], "yoami");
        assert_eq!(result["serverInfo"]["version"], "0.2.0");
    }

    #[tokio::test]
    async fn test_tools_call_stub_response() {
        let req = McpRequest {
            jsonrpc: "2.0".into(),
            method: "tools/call".into(),
            params: serde_json::json!({"name": "p2p_status", "arguments": {}}),
            id: Some(serde_json::json!(3)),
        };
        let resp = dispatch_request(req).await;
        assert!(resp.error.is_none());
        let result = resp.result.unwrap();
        let text = result["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("p2p_status"));
    }

    #[tokio::test]
    async fn test_tools_list_dispatch() {
        let req = McpRequest {
            jsonrpc: "2.0".into(),
            method: "tools/list".into(),
            params: serde_json::json!({}),
            id: Some(serde_json::json!(2)),
        };
        let resp = dispatch_request(req).await;
        assert!(resp.error.is_none());
        let tools = resp.result.unwrap()["tools"].as_array().unwrap().len();
        assert_eq!(tools, 6);
    }
}
