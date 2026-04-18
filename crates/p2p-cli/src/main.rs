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
    /// Key management (rotation and revocation)
    Key {
        #[command(subcommand)]
        action: KeyCommands,
    },
    /// A2A Agent Card directory operations
    #[command(name = "a2a")]
    A2a {
        #[command(subcommand)]
        action: A2aCommands,
    },
    /// Circuit Relay server management
    Relay {
        #[command(subcommand)]
        action: RelayCommands,
    },
}

#[derive(Subcommand)]
pub enum A2aCommands {
    /// Register this agent in the discovery server
    Register {
        #[arg(long)]
        name: String,
        #[arg(long, default_value = "0.3.0")]
        version: String,
        #[arg(long = "cap", num_args = 0..)]
        capabilities: Vec<String>,
        #[arg(long, default_value = "http://localhost:8080")]
        server: String,
    },
    /// Lookup an agent by name
    Lookup {
        name: String,
        #[arg(long, default_value = "http://localhost:8080")]
        server: String,
    },
    /// List all registered agents
    List {
        #[arg(long, default_value = "http://localhost:8080")]
        server: String,
    },
}

#[derive(Subcommand)]
pub enum RelayCommands {
    /// Add a relay server multiaddr to config
    Add { addr: String },
    /// List configured relay servers
    List,
    /// Connect to a relay server via the daemon
    Connect { addr: String },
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
pub enum KeyCommands {
    /// Rotate the local keypair (generates a new key, revokes the old one)
    Rotate,
    /// Revoke a specific public key by hex
    Revoke {
        /// Hex-encoded public key to revoke
        public_key_hex: String,
        /// Optional reason for revocation
        #[arg(long)]
        reason: Option<String>,
    },
    /// List all revoked keys
    ListRevoked,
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
            let key_path = identity_key_path();
            if p2p_crypto::keystore::keypair_exists(&key_path) {
                println!("Already initialized. Fingerprint: {}", {
                    let kp = p2p_crypto::keystore::load_keypair(&key_path)?;
                    kp.public().to_fingerprint_words()
                });
            } else {
                let kp = p2p_crypto::Keypair::generate();
                p2p_crypto::keystore::save_keypair(&key_path, &kp)?;
                println!(
                    "Initialized. Peer ID words: {}",
                    kp.public().to_fingerprint_words()
                );
            }
        }
        Commands::Id { words, .. } => {
            let key_path = identity_key_path();
            let kp = p2p_crypto::keystore::load_keypair(&key_path)
                .map_err(|_| anyhow::anyhow!("Run `p2p init` first"))?;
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
        Commands::Key { action } => {
            use p2p_crypto::rotation::{pubkey_to_hex, rotate_keypair};
            let revoked_path = dirs_data_dir().join("revoked.json");

            match action {
                KeyCommands::Rotate => {
                    let key_path = identity_key_path();
                    let old_kp = p2p_crypto::keystore::load_keypair(&key_path)
                        .map_err(|_| anyhow::anyhow!("Run `p2p init` first"))?;
                    let (new_kp, old_hex) = rotate_keypair(&old_kp);
                    p2p_crypto::keystore::save_keypair(&key_path, &new_kp)?;

                    let mut list = load_revocation_list(&revoked_path);
                    list.revoke(old_hex.clone(), Some("key rotation".into()));
                    save_revocation_list(&revoked_path, &list)?;

                    println!("Key rotated.");
                    println!("  Old key (revoked): {}", old_hex);
                    println!("  New key:           {}", pubkey_to_hex(&new_kp));
                }
                KeyCommands::Revoke {
                    public_key_hex,
                    reason,
                } => {
                    let mut list = load_revocation_list(&revoked_path);
                    if list.revoke(public_key_hex.clone(), reason) {
                        save_revocation_list(&revoked_path, &list)?;
                        println!("Revoked: {}", public_key_hex);
                    } else {
                        println!("Already revoked: {}", public_key_hex);
                    }
                }
                KeyCommands::ListRevoked => {
                    let list = load_revocation_list(&revoked_path);
                    if list.entries().is_empty() {
                        println!("No revoked keys.");
                    } else {
                        for e in list.entries() {
                            println!(
                                "{} (revoked_at={}, reason={})",
                                e.public_key_hex,
                                e.revoked_at,
                                e.reason.as_deref().unwrap_or("—")
                            );
                        }
                    }
                }
            }
        }
        Commands::A2a { action } => {
            use p2p_protocol::a2a::AgentCard;
            match action {
                A2aCommands::Register {
                    name,
                    version,
                    capabilities,
                    server,
                } => {
                    let card = AgentCard::new(&name, "local", &version, capabilities);
                    let resp = http_post(&format!("{server}/a2a/register"), &card).await?;
                    println!("{}", serde_json::to_string_pretty(&resp)?);
                }
                A2aCommands::Lookup { name, server } => {
                    let resp = http_get(&format!("{server}/a2a/lookup?name={name}")).await?;
                    println!("{}", serde_json::to_string_pretty(&resp)?);
                }
                A2aCommands::List { server } => {
                    let resp = http_get(&format!("{server}/a2a/directory")).await?;
                    println!("{}", serde_json::to_string_pretty(&resp)?);
                }
            }
        }
        Commands::Relay { action } => {
            let relay_path = relay_config_path();
            match action {
                RelayCommands::Add { addr } => {
                    let mut list = load_relay_list(&relay_path);
                    if !list.contains(&addr) {
                        list.push(addr.clone());
                        save_relay_list(&relay_path, &list)?;
                    }
                    println!("Added relay: {}", addr);
                }
                RelayCommands::List => {
                    let list = load_relay_list(&relay_path);
                    if list.is_empty() {
                        println!("No relay servers configured.");
                    } else {
                        for addr in &list {
                            println!("{}", addr);
                        }
                    }
                }
                RelayCommands::Connect { addr } => {
                    let resp = send_ipc("relay.connect", serde_json::json!({"addr": addr})).await?;
                    println!("{}", serde_json::to_string_pretty(&resp)?);
                }
            }
        }
    }
    Ok(())
}

async fn http_get(url: &str) -> Result<serde_json::Value> {
    let resp = reqwest::Client::new().get(url).send().await?.json().await?;
    Ok(resp)
}

async fn http_post(url: &str, body: &impl serde::Serialize) -> Result<serde_json::Value> {
    let resp = reqwest::Client::new()
        .post(url)
        .json(body)
        .send()
        .await?
        .json()
        .await?;
    Ok(resp)
}

fn relay_config_path() -> std::path::PathBuf {
    dirs_data_dir().join("relay.json")
}

fn load_relay_list(path: &std::path::Path) -> Vec<String> {
    if let Ok(data) = std::fs::read_to_string(path) {
        serde_json::from_str(&data).unwrap_or_default()
    } else {
        vec![]
    }
}

fn save_relay_list(path: &std::path::Path, list: &[String]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(list)?)?;
    Ok(())
}

fn identity_key_path() -> std::path::PathBuf {
    dirs_data_dir().join("identity.key")
}

fn dirs_data_dir() -> std::path::PathBuf {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        std::path::PathBuf::from(home).join("Library/Application Support/yoami")
    }
    #[cfg(not(target_os = "macos"))]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        std::path::PathBuf::from(home).join(".local/share/yoami")
    }
}

fn load_revocation_list(path: &std::path::Path) -> p2p_crypto::rotation::RevocationList {
    use p2p_crypto::rotation::{RevocationList, RevokedKey};
    if let Ok(data) = std::fs::read_to_string(path) {
        if let Ok(entries) = serde_json::from_str::<Vec<RevokedKey>>(&data) {
            return RevocationList::from_entries(entries);
        }
    }
    RevocationList::new()
}

fn save_revocation_list(
    path: &std::path::Path,
    list: &p2p_crypto::rotation::RevocationList,
) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(list.entries())?;
    std::fs::write(path, json)?;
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

    #[test]
    fn test_cli_parse_a2a_register() {
        let args = Cli::try_parse_from([
            "p2p", "a2a", "register", "--name", "alice", "--cap", "code", "review",
        ])
        .unwrap();
        match args.command {
            Commands::A2a {
                action:
                    A2aCommands::Register {
                        name, capabilities, ..
                    },
            } => {
                assert_eq!(name, "alice");
                assert_eq!(capabilities, vec!["code", "review"]);
            }
            _ => panic!("expected A2a Register"),
        }
    }

    #[test]
    fn test_cli_parse_a2a_lookup() {
        let args = Cli::try_parse_from(["p2p", "a2a", "lookup", "bob"]).unwrap();
        match args.command {
            Commands::A2a {
                action: A2aCommands::Lookup { name, .. },
            } => assert_eq!(name, "bob"),
            _ => panic!("expected A2a Lookup"),
        }
    }

    #[test]
    fn test_cli_parse_a2a_list() {
        let args = Cli::try_parse_from(["p2p", "a2a", "list"]).unwrap();
        assert!(matches!(
            args.command,
            Commands::A2a {
                action: A2aCommands::List { .. }
            }
        ));
    }

    #[test]
    fn test_cli_parse_relay_add() {
        let args =
            Cli::try_parse_from(["p2p", "relay", "add", "/ip4/1.2.3.4/tcp/4001/p2p/12D3abc"])
                .unwrap();
        match args.command {
            Commands::Relay {
                action: RelayCommands::Add { addr },
            } => {
                assert_eq!(addr, "/ip4/1.2.3.4/tcp/4001/p2p/12D3abc");
            }
            _ => panic!("expected Relay Add"),
        }
    }

    #[test]
    fn test_cli_parse_relay_list() {
        let args = Cli::try_parse_from(["p2p", "relay", "list"]).unwrap();
        assert!(matches!(
            args.command,
            Commands::Relay {
                action: RelayCommands::List
            }
        ));
    }

    #[test]
    fn test_cli_parse_relay_connect() {
        let args = Cli::try_parse_from([
            "p2p",
            "relay",
            "connect",
            "/ip4/1.2.3.4/tcp/4001/p2p/12D3abc",
        ])
        .unwrap();
        match args.command {
            Commands::Relay {
                action: RelayCommands::Connect { addr },
            } => {
                assert_eq!(addr, "/ip4/1.2.3.4/tcp/4001/p2p/12D3abc");
            }
            _ => panic!("expected Relay Connect"),
        }
    }
}
