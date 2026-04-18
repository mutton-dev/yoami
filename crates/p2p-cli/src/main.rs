pub mod launchd;
pub mod systemd;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "p2p", about = "Yoami P2P agent communication CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize keypair and config directory
    Init,
    /// Show local peer identity
    Id {
        #[arg(long)]
        words: bool,
        #[arg(long)]
        qr: bool,
    },
    /// Daemon management
    Daemon {
        #[command(subcommand)]
        action: DaemonCommands,
    },
    /// Peer management
    Peer {
        #[command(subcommand)]
        action: PeerCommands,
    },
    /// Send a message to a peer
    Send { peer: String, message: String },
    /// Receive messages
    Recv {
        #[arg(long)]
        follow: bool,
        #[arg(long)]
        from: Option<String>,
        #[arg(long)]
        since: Option<i64>,
    },
    /// Show node status
    Status,
    /// Channel operations
    Channel {
        #[command(subcommand)]
        action: ChannelCommands,
    },
    /// File transfer operations
    File {
        #[command(subcommand)]
        action: FileCommands,
    },
}

#[derive(Subcommand)]
pub enum ChannelCommands {
    /// Join a channel
    Join { name: String },
    /// Leave a channel
    Leave { name: String },
    /// Send a message to a channel
    Send { name: String, message: String },
    /// List joined channels
    List,
}

#[derive(Subcommand)]
pub enum FileCommands {
    /// Offer a file to a peer
    Offer { peer_id: String, path: String },
    /// Accept a file offer
    Accept { offer_id: String },
    /// List pending file offers
    List,
}

#[derive(Subcommand)]
pub enum DaemonCommands {
    Start,
    Stop,
    Status,
    InstallService,
    UninstallService,
    /// Start MCP server on stdio
    Mcp,
}

#[derive(Subcommand)]
pub enum PeerCommands {
    Add {
        name: String,
        peer_id: String,
        #[arg(long)]
        addr: String,
        #[arg(long)]
        accept_fingerprint: String,
    },
    List,
    Block {
        peer_id: String,
    },
    /// Approve a pending peer
    Approve {
        peer_id: String,
    },
    /// List pending peers awaiting approval
    Pending,
}

pub fn build_ipc_request(method: &str, params: serde_json::Value, id: u64) -> serde_json::Value {
    serde_json::json!({
        "jsonrpc": "2.0",
        "method": method,
        "params": params,
        "id": id
    })
}

async fn send_ipc(method: &str, params: serde_json::Value) -> Result<serde_json::Value> {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::UnixStream;

    let socket_path =
        std::env::var("YOAMI_SOCKET").unwrap_or_else(|_| "/tmp/yoami-daemon.sock".to_string());

    let stream = UnixStream::connect(&socket_path)
        .await
        .map_err(|_| anyhow::anyhow!("daemon not running (socket: {})", socket_path))?;

    let (reader, mut writer) = stream.into_split();
    let req = build_ipc_request(method, params, 1);
    let mut line = serde_json::to_string(&req)?;
    line.push('\n');
    writer.write_all(line.as_bytes()).await?;

    let mut buf = String::new();
    BufReader::new(reader).read_line(&mut buf).await?;
    Ok(serde_json::from_str(&buf)?)
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Status => {
            let resp = send_ipc("status", serde_json::json!({})).await?;
            println!("{}", serde_json::to_string_pretty(&resp)?);
        }
        Commands::Send { peer, message } => {
            let resp =
                send_ipc("send", serde_json::json!({"to": peer, "message": message})).await?;
            println!("{}", serde_json::to_string_pretty(&resp)?);
        }
        Commands::Init => {
            let kp = p2p_crypto::Keypair::generate();
            println!(
                "Initialized. Peer ID words: {}",
                kp.public().to_fingerprint_words()
            );
        }
        Commands::Id { words, .. } => {
            let kp = p2p_crypto::Keypair::generate(); // TODO: load from disk
            if words {
                println!("{}", kp.public().to_fingerprint_words());
            } else {
                println!("{}", base64_encode(kp.public().as_bytes()));
            }
        }
        Commands::Peer { action } => match action {
            PeerCommands::List => {
                let resp = send_ipc("peer_list", serde_json::json!({})).await?;
                println!("{}", serde_json::to_string_pretty(&resp)?);
            }
            PeerCommands::Add {
                name,
                peer_id,
                addr,
                accept_fingerprint,
            } => {
                let resp = send_ipc(
                    "peer_add",
                    serde_json::json!({
                        "name": name, "peer_id": peer_id,
                        "addr": addr, "fingerprint": accept_fingerprint
                    }),
                )
                .await?;
                println!("{}", serde_json::to_string_pretty(&resp)?);
            }
            PeerCommands::Block { peer_id } => {
                let resp = send_ipc("peer_block", serde_json::json!({"peer_id": peer_id})).await?;
                println!("{}", serde_json::to_string_pretty(&resp)?);
            }
            PeerCommands::Approve { peer_id } => {
                let resp =
                    send_ipc("peer.approve", serde_json::json!({"peer_id": peer_id})).await?;
                println!("{}", serde_json::to_string_pretty(&resp)?);
            }
            PeerCommands::Pending => {
                let resp = send_ipc("peer.pending", serde_json::json!({})).await?;
                println!("{}", serde_json::to_string_pretty(&resp)?);
            }
        },
        Commands::Channel { action } => match action {
            ChannelCommands::Join { name } => {
                let resp = send_ipc("channel.join", serde_json::json!({"name": name})).await?;
                println!("{}", serde_json::to_string_pretty(&resp)?);
            }
            ChannelCommands::Leave { name } => {
                let resp = send_ipc("channel.leave", serde_json::json!({"name": name})).await?;
                println!("{}", serde_json::to_string_pretty(&resp)?);
            }
            ChannelCommands::Send { name, message } => {
                let resp = send_ipc(
                    "channel.send",
                    serde_json::json!({"name": name, "message": message}),
                )
                .await?;
                println!("{}", serde_json::to_string_pretty(&resp)?);
            }
            ChannelCommands::List => {
                let resp = send_ipc("channel.list", serde_json::json!({})).await?;
                println!("{}", serde_json::to_string_pretty(&resp)?);
            }
        },
        Commands::File { action } => match action {
            FileCommands::Offer { peer_id, path } => {
                let resp = send_ipc(
                    "file.offer",
                    serde_json::json!({"peer_id": peer_id, "path": path}),
                )
                .await?;
                println!("{}", serde_json::to_string_pretty(&resp)?);
            }
            FileCommands::Accept { offer_id } => {
                let resp =
                    send_ipc("file.accept", serde_json::json!({"offer_id": offer_id})).await?;
                println!("{}", serde_json::to_string_pretty(&resp)?);
            }
            FileCommands::List => {
                let resp = send_ipc("file.list", serde_json::json!({})).await?;
                println!("{}", serde_json::to_string_pretty(&resp)?);
            }
        },
        Commands::Recv {
            follow,
            from,
            since,
        } => {
            println!("recv --follow={follow} --from={from:?} --since={since:?}  [stub]");
        }
        Commands::Daemon { action } => match action {
            DaemonCommands::Status => {
                let resp = send_ipc("status", serde_json::json!({})).await?;
                println!("{}", serde_json::to_string_pretty(&resp)?);
            }
            DaemonCommands::Start => println!(
                "Run `p2p daemon install-service` for auto-start, or run `p2p-daemon` directly"
            ),
            DaemonCommands::Stop => {
                let _ = std::process::Command::new("launchctl")
                    .args(["stop", "com.yoami.daemon"])
                    .status();
            }
            DaemonCommands::InstallService => launchd::install_service()?,
            DaemonCommands::UninstallService => launchd::uninstall_service()?,
            DaemonCommands::Mcp => {
                p2p_daemon::mcp::run_mcp_server().await?;
            }
        },
    }
    Ok(())
}

fn base64_encode(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    for b in bytes {
        write!(s, "{b:02x}").unwrap();
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn test_cli_parse_send() {
        let args = Cli::try_parse_from(["p2p", "send", "alice", "hello world"]).unwrap();
        match args.command {
            Commands::Send { peer, message } => {
                assert_eq!(peer, "alice");
                assert_eq!(message, "hello world");
            }
            _ => panic!("expected Send"),
        }
    }

    #[test]
    fn test_cli_parse_peer_add() {
        let args = Cli::try_parse_from([
            "p2p",
            "peer",
            "add",
            "alice",
            "12D3...",
            "--addr",
            "/ip4/192.168.1.10/tcp/5000",
            "--accept-fingerprint",
            "alpha-bravo-charlie-delta",
        ])
        .unwrap();
        match args.command {
            Commands::Peer {
                action:
                    PeerCommands::Add {
                        name,
                        peer_id: _,
                        addr: _,
                        accept_fingerprint,
                    },
            } => {
                assert_eq!(name, "alice");
                assert_eq!(accept_fingerprint, "alpha-bravo-charlie-delta");
            }
            _ => panic!("expected Peer Add"),
        }
    }

    #[test]
    fn test_cli_parse_recv_follow() {
        let args = Cli::try_parse_from(["p2p", "recv", "--follow"]).unwrap();
        match args.command {
            Commands::Recv {
                follow,
                from,
                since: _,
            } => {
                assert!(follow);
                assert!(from.is_none());
            }
            _ => panic!("expected Recv"),
        }
    }

    #[test]
    fn test_ipc_request_build() {
        let req = build_ipc_request("status", serde_json::json!({}), 1);
        assert_eq!(req["method"], "status");
        assert_eq!(req["id"], 1);
    }
}
