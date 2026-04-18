use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{mpsc, oneshot};
use tokio::time::{timeout, Duration};
use tracing::{error, info};

use crate::command::NodeCommand;

const IPC_TIMEOUT: Duration = Duration::from_secs(30);
pub const SOCKET_PATH: &str = "/tmp/yoami-daemon.sock";

#[derive(Debug, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub method: String,
    pub params: serde_json::Value,
    pub id: u64,
}

#[derive(Debug, Serialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
    pub id: u64,
}

#[derive(Debug, Serialize)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
}

impl JsonRpcResponse {
    pub fn success(id: u64, result: serde_json::Value) -> Self {
        Self {
            jsonrpc: "2.0".into(),
            result: Some(result),
            error: None,
            id,
        }
    }

    pub fn error(id: u64, code: i32, message: &str) -> Self {
        Self {
            jsonrpc: "2.0".into(),
            result: None,
            error: Some(JsonRpcError {
                code,
                message: message.into(),
            }),
            id,
        }
    }
}

pub async fn handle_connection(stream: UnixStream, cmd_tx: mpsc::Sender<NodeCommand>) {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();

    loop {
        let line_result = timeout(IPC_TIMEOUT, lines.next_line()).await;
        let line = match line_result {
            Err(_) => break,       // timeout
            Ok(Err(_)) => break,   // io error
            Ok(Ok(None)) => break, // EOF
            Ok(Ok(Some(l))) => l,
        };

        let response = match serde_json::from_str::<JsonRpcRequest>(&line) {
            Err(_) => JsonRpcResponse::error(0, -32700, "Parse error"),
            Ok(req) => dispatch(req, &cmd_tx).await,
        };
        let mut out = serde_json::to_string(&response).unwrap();
        out.push('\n');
        if writer.write_all(out.as_bytes()).await.is_err() {
            break;
        }
    }
}

async fn dispatch(req: JsonRpcRequest, cmd_tx: &mpsc::Sender<NodeCommand>) -> JsonRpcResponse {
    match req.method.as_str() {
        "status" => JsonRpcResponse::success(req.id, serde_json::json!({"status": "running"})),
        "send" => JsonRpcResponse::success(req.id, serde_json::json!({"queued": true})),
        "peer_add" | "peer_list" | "peer_block" => {
            JsonRpcResponse::success(req.id, serde_json::json!({"ok": true}))
        }
        "peer.approve" => JsonRpcResponse::success(req.id, serde_json::json!({"ok": true})),
        "peer.pending" => JsonRpcResponse::success(req.id, serde_json::json!([])),
        "channel.join" => {
            let name = req.params["name"].as_str().unwrap_or("").to_string();
            let (tx_reply, rx_reply) = oneshot::channel();
            let _ = cmd_tx
                .send(NodeCommand::ChannelJoin {
                    name,
                    reply: tx_reply,
                })
                .await;
            match rx_reply.await {
                Ok(Ok(())) => JsonRpcResponse::success(req.id, serde_json::json!({"ok": true})),
                Ok(Err(e)) => JsonRpcResponse::error(req.id, -32000, &e),
                Err(_) => JsonRpcResponse::error(req.id, -32000, "channel closed"),
            }
        }
        "channel.leave" => {
            let name = req.params["name"].as_str().unwrap_or("").to_string();
            let (tx_reply, rx_reply) = oneshot::channel();
            let _ = cmd_tx
                .send(NodeCommand::ChannelLeave {
                    name,
                    reply: tx_reply,
                })
                .await;
            match rx_reply.await {
                Ok(Ok(())) => JsonRpcResponse::success(req.id, serde_json::json!({"ok": true})),
                Ok(Err(e)) => JsonRpcResponse::error(req.id, -32000, &e),
                Err(_) => JsonRpcResponse::error(req.id, -32000, "channel closed"),
            }
        }
        "channel.send" => {
            let name = req.params["name"].as_str().unwrap_or("").to_string();
            let message = req.params["message"].as_str().unwrap_or("").to_string();
            let (tx_reply, rx_reply) = oneshot::channel();
            let _ = cmd_tx
                .send(NodeCommand::ChannelSend {
                    name,
                    message,
                    reply: tx_reply,
                })
                .await;
            match rx_reply.await {
                Ok(Ok(())) => JsonRpcResponse::success(req.id, serde_json::json!({"ok": true})),
                Ok(Err(e)) => JsonRpcResponse::error(req.id, -32000, &e),
                Err(_) => JsonRpcResponse::error(req.id, -32000, "channel closed"),
            }
        }
        "channel.list" => {
            let (tx_reply, rx_reply) = oneshot::channel();
            let _ = cmd_tx
                .send(NodeCommand::ChannelList { reply: tx_reply })
                .await;
            match rx_reply.await {
                Ok(channels) => JsonRpcResponse::success(req.id, serde_json::json!(channels)),
                Err(_) => JsonRpcResponse::error(req.id, -32000, "channel closed"),
            }
        }
        "file.offer" => {
            let offer_id = uuid::Uuid::new_v4().to_string();
            JsonRpcResponse::success(
                req.id,
                serde_json::json!({"ok": true, "offer_id": offer_id}),
            )
        }
        "file.accept" => JsonRpcResponse::success(req.id, serde_json::json!({"ok": true})),
        "file.list" => JsonRpcResponse::success(req.id, serde_json::json!([])),
        "relay.connect" => {
            let addr_str = req.params["addr"].as_str().unwrap_or("").to_string();
            match addr_str.parse::<libp2p::Multiaddr>() {
                Ok(relay_addr) => {
                    let (tx_reply, rx_reply) = oneshot::channel();
                    match cmd_tx
                        .send(NodeCommand::RelayConnect {
                            relay_addr,
                            reply: tx_reply,
                        })
                        .await
                    {
                        Ok(_) => match rx_reply.await {
                            Ok(Ok(_)) => {
                                JsonRpcResponse::success(req.id, serde_json::json!({"ok": true}))
                            }
                            Ok(Err(e)) => JsonRpcResponse::error(req.id, -32000, &e),
                            Err(_) => JsonRpcResponse::error(req.id, -32000, "channel closed"),
                        },
                        Err(_) => JsonRpcResponse::error(req.id, -32000, "daemon unavailable"),
                    }
                }
                Err(e) => JsonRpcResponse::error(req.id, -32602, &e.to_string()),
            }
        }
        _ => JsonRpcResponse::error(req.id, -32601, "Method not found"),
    }
}

pub async fn start_ipc_server(
    socket_path: &str,
    cmd_tx: mpsc::Sender<NodeCommand>,
) -> tokio::io::Result<()> {
    let _ = std::fs::remove_file(socket_path);
    let listener = UnixListener::bind(socket_path)?;
    info!("IPC server listening on {}", socket_path);

    loop {
        match listener.accept().await {
            Ok((stream, _)) => {
                let tx = cmd_tx.clone();
                tokio::spawn(handle_connection(stream, tx));
            }
            Err(e) => {
                error!("IPC accept error: {}", e);
                break;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_parse_send_request() {
        let json = r#"{"jsonrpc":"2.0","method":"send","params":{"to":"peer-a","message":"hello"},"id":1}"#;
        let req: JsonRpcRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.method, "send");
        assert_eq!(req.id, 1);
    }

    #[tokio::test]
    async fn test_parse_status_request() {
        let json = r#"{"jsonrpc":"2.0","method":"status","params":{},"id":2}"#;
        let req: JsonRpcRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.method, "status");
    }

    #[tokio::test]
    async fn test_error_response_format() {
        let err = JsonRpcResponse::error(1, -32601, "Method not found");
        let json = serde_json::to_string(&err).unwrap();
        assert!(json.contains("\"error\""));
        assert!(json.contains("-32601"));
    }

    #[tokio::test]
    async fn test_success_response_format() {
        let ok = JsonRpcResponse::success(1, serde_json::json!({"status": "ok"}));
        let json = serde_json::to_string(&ok).unwrap();
        assert!(json.contains("\"result\""));
    }

    #[tokio::test]
    async fn test_unknown_method_returns_error() {
        let (tx, _rx) = mpsc::channel(8);
        let req = JsonRpcRequest {
            jsonrpc: "2.0".into(),
            method: "unknown".into(),
            params: serde_json::json!({}),
            id: 99,
        };
        let resp = dispatch(req, &tx).await;
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("-32601"));
        assert!(json.contains("\"error\""));
    }

    #[tokio::test]
    async fn test_status_dispatch_returns_running() {
        let (tx, _rx) = mpsc::channel(8);
        let req = JsonRpcRequest {
            jsonrpc: "2.0".into(),
            method: "status".into(),
            params: serde_json::json!({}),
            id: 3,
        };
        let resp = dispatch(req, &tx).await;
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("running"));
        assert!(json.contains("\"result\""));
    }
}
