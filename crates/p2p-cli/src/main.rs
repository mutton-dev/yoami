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
    /// Key management (rotation, revocation, backup)
    Key {
        #[command(subcommand)]
        action: KeyCommands,
    },
    /// Export keys, AgentCard, and allowlist for self-host migration
    Export {
        /// Output file path (default: yoami-export.json)
        #[arg(long, default_value = "yoami-export.json")]
        out: String,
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
    /// Yoami Cloud account management
    Cloud {
        #[command(subcommand)]
        action: CloudCommands,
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
        /// API key for Yoami Cloud (auto-loaded from cloud.json if omitted)
        #[arg(long)]
        api_key: Option<String>,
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
pub enum CloudCommands {
    /// Authenticate with a Yoami Cloud server and save credentials
    Login {
        /// Cloud API server URL
        #[arg(long)]
        server: String,
        /// API key (prompted interactively if omitted)
        #[arg(long)]
        key: Option<String>,
    },
    /// Show current cloud configuration and connectivity
    Status,
    /// Remove saved cloud credentials
    Logout,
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
    /// Encrypt and upload keystore to Yoami Cloud
    Backup {
        /// Cloud API URL (auto-loaded from cloud.json if omitted)
        #[arg(long)]
        cloud: Option<String>,
    },
    /// Download and decrypt keystore from Yoami Cloud
    Recover {
        /// Cloud API URL (auto-loaded from cloud.json if omitted)
        #[arg(long)]
        cloud: Option<String>,
    },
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
                KeyCommands::Backup { cloud } => {
                    let cfg = load_cloud_config();
                    let server = cloud
                        .or_else(|| cfg.as_ref().map(|c| c.server.clone()))
                        .ok_or_else(|| anyhow::anyhow!("no cloud URL — run `p2p cloud login` or use --cloud"))?;
                    let api_key = cfg.map(|c| c.api_key).ok_or_else(|| {
                        anyhow::anyhow!("not logged in — run `p2p cloud login`")
                    })?;

                    eprint!("Encryption password: ");
                    let mut password = String::new();
                    std::io::stdin().read_line(&mut password)?;
                    let password = password.trim();

                    let key_bytes = std::fs::read(identity_key_path())?;
                    let encrypted = p2p_crypto::backup::encrypt_keystore(&key_bytes, password);

                    let client = reqwest::Client::new();
                    let resp = client
                        .put(format!("{}/backup/keystore", server))
                        .header("Authorization", format!("Bearer {}", api_key))
                        .json(&serde_json::json!({"encrypted_blob": encrypted}))
                        .send()
                        .await?;
                    if resp.status().is_success() {
                        println!("Keystore backed up successfully.");
                    } else {
                        anyhow::bail!("backup failed: {}", resp.status());
                    }
                }
                KeyCommands::Recover { cloud } => {
                    let cfg = load_cloud_config();
                    let server = cloud
                        .or_else(|| cfg.as_ref().map(|c| c.server.clone()))
                        .ok_or_else(|| anyhow::anyhow!("no cloud URL — run `p2p cloud login` or use --cloud"))?;
                    let api_key = cfg.map(|c| c.api_key).ok_or_else(|| {
                        anyhow::anyhow!("not logged in — run `p2p cloud login`")
                    })?;

                    let client = reqwest::Client::new();
                    let resp = client
                        .get(format!("{}/backup/keystore", server))
                        .header("Authorization", format!("Bearer {}", api_key))
                        .send()
                        .await?;
                    if !resp.status().is_success() {
                        anyhow::bail!("no backup found or unauthorized");
                    }
                    let body: serde_json::Value = resp.json().await?;
                    let encrypted: Vec<u8> = serde_json::from_value(body["encrypted_blob"].clone())?;

                    eprint!("Decryption password: ");
                    let mut password = String::new();
                    std::io::stdin().read_line(&mut password)?;
                    let password = password.trim();

                    let key_bytes = p2p_crypto::backup::decrypt_keystore(&encrypted, password)
                        .map_err(|e| anyhow::anyhow!("{}", e))?;

                    let key_path = identity_key_path();
                    if let Some(parent) = key_path.parent() {
                        std::fs::create_dir_all(parent)?;
                    }
                    std::fs::write(&key_path, &key_bytes)?;
                    println!("Keystore recovered successfully.");
                }
            }
        }
        Commands::Export { out } => {
            let key_path = identity_key_path();
            let revoked_path = dirs_data_dir().join("revoked.json");
            let relay_path = relay_config_path();

            let key_bytes = std::fs::read(&key_path)
                .map(|b| base64_encode(&b))
                .unwrap_or_default();
            let revoked = std::fs::read_to_string(&revoked_path).unwrap_or_else(|_| "[]".into());
            let relays = std::fs::read_to_string(&relay_path).unwrap_or_else(|_| "[]".into());

            let export = serde_json::json!({
                "version": "1",
                "exported_at": std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
                "identity_key_hex": key_bytes,
                "revoked_keys": serde_json::from_str::<serde_json::Value>(&revoked).unwrap_or_default(),
                "relay_servers": serde_json::from_str::<serde_json::Value>(&relays).unwrap_or_default(),
            });
            std::fs::write(&out, serde_json::to_string_pretty(&export)?)?;
            println!("Exported to {}", out);
        }
        Commands::A2a { action } => {
            use p2p_protocol::a2a::AgentCard;
            match action {
                A2aCommands::Register {
                    name,
                    version,
                    capabilities,
                    server,
                    api_key,
                } => {
                    let key = api_key.or_else(|| load_cloud_config().map(|c| c.api_key));
                    let card = AgentCard::new(&name, "local", &version, capabilities);
                    let resp =
                        http_post_with_key(&format!("{server}/a2a/register"), &card, key.as_deref())
                            .await?;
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
        Commands::Cloud { action } => match action {
            CloudCommands::Login { server, key } => {
                let api_key = match key {
                    Some(k) => k,
                    None => {
                        eprint!("API key: ");
                        let mut buf = String::new();
                        std::io::stdin().read_line(&mut buf)?;
                        buf.trim().to_string()
                    }
                };
                if api_key.is_empty() {
                    anyhow::bail!("API key cannot be empty");
                }
                let cfg = CloudConfig {
                    server: server.clone(),
                    api_key,
                };
                save_cloud_config(&cfg)?;
                println!("Logged in to {}", server);
            }
            CloudCommands::Status => {
                match load_cloud_config() {
                    None => println!("Not logged in. Run `p2p cloud login --server <url>`"),
                    Some(cfg) => {
                        println!("Server:  {}", cfg.server);
                        println!("API key: {}…", &cfg.api_key[..cfg.api_key.len().min(8)]);
                        match http_get(&format!("{}/health", cfg.server)).await {
                            Ok(resp) => {
                                println!("Health:  {}", resp.get("status").and_then(|v| v.as_str()).unwrap_or("unknown"));
                            }
                            Err(e) => println!("Health:  unreachable ({})", e),
                        }
                    }
                }
            }
            CloudCommands::Logout => {
                let path = cloud_config_path();
                if path.exists() {
                    std::fs::remove_file(&path)?;
                    println!("Logged out. Credentials removed.");
                } else {
                    println!("Not logged in.");
                }
            }
        },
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

async fn http_post_with_key(
    url: &str,
    body: &impl serde::Serialize,
    api_key: Option<&str>,
) -> Result<serde_json::Value> {
    let mut req = reqwest::Client::new().post(url).json(body);
    if let Some(key) = api_key {
        req = req.header("X-Api-Key", key);
    }
    Ok(req.send().await?.json().await?)
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct CloudConfig {
    pub server: String,
    pub api_key: String,
}

fn cloud_config_path() -> std::path::PathBuf {
    dirs_data_dir().join("cloud.json")
}

fn load_cloud_config() -> Option<CloudConfig> {
    let path = cloud_config_path();
    let data = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&data).ok()
}

fn save_cloud_config(cfg: &CloudConfig) -> Result<()> {
    let path = cloud_config_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, serde_json::to_string_pretty(cfg)?)?;
    Ok(())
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

    #[test]
    fn test_cli_parse_cloud_login() {
        let args = Cli::try_parse_from([
            "p2p",
            "cloud",
            "login",
            "--server",
            "https://cloud.yoami.net",
            "--key",
            "yk_test123",
        ])
        .unwrap();
        match args.command {
            Commands::Cloud {
                action: CloudCommands::Login { server, key },
            } => {
                assert_eq!(server, "https://cloud.yoami.net");
                assert_eq!(key, Some("yk_test123".to_string()));
            }
            _ => panic!("expected Cloud Login"),
        }
    }

    #[test]
    fn test_cli_parse_cloud_status() {
        let args = Cli::try_parse_from(["p2p", "cloud", "status"]).unwrap();
        assert!(matches!(
            args.command,
            Commands::Cloud {
                action: CloudCommands::Status
            }
        ));
    }

    #[test]
    fn test_cli_parse_cloud_logout() {
        let args = Cli::try_parse_from(["p2p", "cloud", "logout"]).unwrap();
        assert!(matches!(
            args.command,
            Commands::Cloud {
                action: CloudCommands::Logout
            }
        ));
    }

    #[test]
    fn test_cloud_config_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cloud.json");

        let cfg = CloudConfig {
            server: "https://cloud.yoami.net".to_string(),
            api_key: "yk_abc123".to_string(),
        };
        let json = serde_json::to_string_pretty(&cfg).unwrap();
        std::fs::write(&path, &json).unwrap();

        let loaded: CloudConfig = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(loaded.server, "https://cloud.yoami.net");
        assert_eq!(loaded.api_key, "yk_abc123");
    }

    #[test]
    fn test_cli_parse_a2a_register_with_api_key() {
        let args = Cli::try_parse_from([
            "p2p", "a2a", "register", "--name", "myagent", "--api-key", "yk_xyz",
        ])
        .unwrap();
        match args.command {
            Commands::A2a {
                action: A2aCommands::Register { name, api_key, .. },
            } => {
                assert_eq!(name, "myagent");
                assert_eq!(api_key, Some("yk_xyz".to_string()));
            }
            _ => panic!("expected A2a Register"),
        }
    }
}
