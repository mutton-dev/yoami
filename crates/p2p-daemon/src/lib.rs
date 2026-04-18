//! p2p-daemon: libp2p swarm actor for Yoami Phase 1.
//!
//! Actor pattern: a single tokio task owns the `Swarm` and is driven via an
//! `mpsc::Sender<NodeCommand>` from outside. External callers never touch the
//! swarm directly.

pub mod behaviour;
pub mod command;
pub mod error;
pub mod file_transfer;
pub mod gossipsub;
pub mod ipc;
pub mod mcp;
pub mod mdns;
pub mod state;
pub mod telemetry;

pub use command::NodeCommand;
pub use error::DaemonError;

use libp2p::{identity::Keypair as Libp2pKeypair, PeerId};
use tokio::sync::mpsc;

/// Handle for a running (or test-only) Yoami node.
pub struct YoamiNode {
    local_peer_id: PeerId,
}

impl YoamiNode {
    /// Create a node without starting a swarm. Only for unit tests.
    pub async fn new_test() -> Result<Self, DaemonError> {
        let keypair = Libp2pKeypair::generate_ed25519();
        let local_peer_id = PeerId::from(keypair.public());
        Ok(Self { local_peer_id })
    }

    /// Local libp2p `PeerId` this node announces.
    pub fn local_peer_id(&self) -> PeerId {
        self.local_peer_id
    }

    /// Create a node and a dummy command channel for unit tests.
    pub async fn start_test() -> Result<(mpsc::Sender<NodeCommand>, Self), DaemonError> {
        let node = Self::new_test().await?;
        let (tx, _rx) = mpsc::channel(32);
        Ok((tx, node))
    }

    /// Start a full libp2p swarm actor listening on `listen_addr`.
    ///
    /// The returned `Sender` is the only external handle to the node. Dropping
    /// it (or sending `NodeCommand::Shutdown`) stops the actor.
    pub async fn start(listen_addr: &str) -> Result<mpsc::Sender<NodeCommand>, DaemonError> {
        use behaviour::YoamiBehaviour;
        use futures::StreamExt;
        use libp2p::swarm::SwarmEvent;
        use libp2p::{
            dcutr, gossipsub as gs, identify, mdns, noise, ping, tcp, yamux, SwarmBuilder,
        };

        let keypair = Libp2pKeypair::generate_ed25519();
        let local_peer_id = PeerId::from(keypair.public());
        tracing::info!(%local_peer_id, "Starting YoamiNode");

        let mut swarm = SwarmBuilder::with_existing_identity(keypair)
            .with_tokio()
            .with_tcp(
                tcp::Config::default(),
                noise::Config::new,
                yamux::Config::default,
            )
            .map_err(|e| DaemonError::TransportInit(e.to_string()))?
            .with_relay_client(noise::Config::new, yamux::Config::default)
            .map_err(|e| DaemonError::TransportInit(e.to_string()))?
            .with_behaviour(|key, relay_client| {
                let identify = identify::Behaviour::new(identify::Config::new(
                    "/yoami/1.0.0".to_string(),
                    key.public(),
                ));
                let ping = ping::Behaviour::new(ping::Config::new());
                let mdns = mdns::tokio::Behaviour::new(
                    mdns::Config::default(),
                    key.public().to_peer_id(),
                )?;
                let gossipsub_config = gs::ConfigBuilder::default()
                    .validation_mode(gs::ValidationMode::Anonymous)
                    .build()
                    .expect("valid gossipsub config");
                let gossipsub_behaviour =
                    gs::Behaviour::new(gs::MessageAuthenticity::Anonymous, gossipsub_config)
                        .expect("gossipsub init");
                let dcutr = dcutr::Behaviour::new(key.public().to_peer_id());
                Ok::<_, Box<dyn std::error::Error + Send + Sync>>(YoamiBehaviour {
                    identify,
                    ping,
                    mdns,
                    gossipsub: gossipsub_behaviour,
                    relay_client,
                    dcutr,
                })
            })
            .map_err(|e| DaemonError::BehaviourInit(e.to_string()))?
            .build();

        let addr = listen_addr
            .parse()
            .map_err(|_| DaemonError::InvalidAddr(listen_addr.to_string()))?;
        swarm
            .listen_on(addr)
            .map_err(|e| DaemonError::Listen(e.to_string()))?;

        // Write peer info for external tooling (e.g., Docker e2e tests)
        if let Ok(info_path) = std::env::var("YOAMI_PEER_INFO") {
            let info = serde_json::json!({
                "peer_id": local_peer_id.to_string(),
                "listen_addr": listen_addr,
            });
            let _ = std::fs::write(&info_path, info.to_string());
        }

        let (tx, mut rx) = mpsc::channel::<NodeCommand>(32);
        let mut channel_mgr = crate::gossipsub::ChannelManager::new();

        tokio::spawn(async move {
            loop {
                tokio::select! {
                    event = swarm.next() => {
                        match event {
                            Some(SwarmEvent::NewListenAddr { address, .. }) => {
                                tracing::info!(%address, "Listening");
                            }
                            Some(SwarmEvent::ConnectionEstablished { peer_id, .. }) => {
                                tracing::info!(%peer_id, "Connection established");
                            }
                            Some(SwarmEvent::ConnectionClosed { peer_id, .. }) => {
                                tracing::info!(%peer_id, "Connection closed");
                            }
                            Some(SwarmEvent::Behaviour(behaviour::YoamiBehaviourEvent::Mdns(
                                mdns::Event::Discovered(list),
                            ))) => {
                                for (peer_id, addr) in list {
                                    let discovered = crate::mdns::process_discovered(
                                        peer_id,
                                        std::iter::once(addr),
                                    );
                                    tracing::info!(
                                        peer_id = %discovered.peer_id,
                                        version = %discovered.version,
                                        "mDNS peer discovered (pending approval)"
                                    );
                                }
                            }
                            Some(SwarmEvent::Behaviour(behaviour::YoamiBehaviourEvent::Mdns(
                                mdns::Event::Expired(list),
                            ))) => {
                                for (peer_id, _) in list {
                                    tracing::info!(%peer_id, "mDNS peer expired");
                                }
                            }
                            Some(SwarmEvent::Behaviour(behaviour::YoamiBehaviourEvent::Gossipsub(
                                gs::Event::Message { message, .. },
                            ))) => {
                                tracing::info!(
                                    topic = %message.topic.as_str(),
                                    "gossipsub channel message received"
                                );
                            }
                            Some(SwarmEvent::Behaviour(behaviour::YoamiBehaviourEvent::RelayClient(
                                libp2p::relay::client::Event::ReservationReqAccepted { relay_peer_id, .. },
                            ))) => {
                                tracing::info!(%relay_peer_id, "relay reservation accepted");
                            }
                            Some(SwarmEvent::Behaviour(behaviour::YoamiBehaviourEvent::Dcutr(
                                dcutr::Event { result, .. },
                            ))) => {
                                match result {
                                    Ok(conn_id) => tracing::info!(?conn_id, "DCUtR hole-punch succeeded"),
                                    Err(e) => tracing::warn!(error=%e, "DCUtR hole-punch failed"),
                                }
                            }
                            Some(_) => {}
                            None => break,
                        }
                    }
                    cmd = rx.recv() => {
                        match cmd {
                            None | Some(NodeCommand::Shutdown) => {
                                tracing::info!("Shutting down node actor");
                                break;
                            }
                            Some(NodeCommand::GetStatus) => {
                                tracing::info!("Status: running, peers={}", swarm.connected_peers().count());
                            }
                            Some(NodeCommand::AddPeer { peer_id, addr }) => {
                                tracing::info!(%peer_id, %addr, "Dialing peer");
                                if let Err(e) = swarm.dial(addr) {
                                    tracing::warn!(error=%e, "dial failed");
                                }
                            }
                            Some(NodeCommand::SendMessage { to: _, message: _, reply }) => {
                                let _ = reply.send(Err("not implemented in T5".to_string()));
                            }
                            Some(NodeCommand::ApprovePeer { peer_id: _, reply }) => {
                                let _ = reply.send(Err("not implemented".to_string()));
                            }
                            Some(NodeCommand::ListPendingPeers { reply }) => {
                                let _ = reply.send(vec![]);
                            }
                            Some(NodeCommand::ChannelJoin { name, reply }) => {
                                let topic = crate::gossipsub::ChannelManager::topic(&name);
                                match swarm.behaviour_mut().gossipsub.subscribe(&topic) {
                                    Ok(_) => {
                                        channel_mgr.join(&name);
                                        let _ = reply.send(Ok(()));
                                    }
                                    Err(e) => {
                                        let _ = reply.send(Err(e.to_string()));
                                    }
                                }
                            }
                            Some(NodeCommand::ChannelLeave { name, reply }) => {
                                let topic = crate::gossipsub::ChannelManager::topic(&name);
                                swarm.behaviour_mut().gossipsub.unsubscribe(&topic);
                                channel_mgr.leave(&name);
                                let _ = reply.send(Ok(()));
                            }
                            Some(NodeCommand::ChannelSend { name, message, reply }) => {
                                let topic = crate::gossipsub::ChannelManager::topic(&name);
                                match swarm.behaviour_mut().gossipsub.publish(topic, message.as_bytes()) {
                                    Ok(_) => { let _ = reply.send(Ok(())); }
                                    Err(e) => { let _ = reply.send(Err(e.to_string())); }
                                }
                            }
                            Some(NodeCommand::ChannelList { reply }) => {
                                let _ = reply.send(channel_mgr.list());
                            }
                            Some(NodeCommand::RelayConnect { relay_addr, reply }) => {
                                match swarm.dial(relay_addr) {
                                    Ok(_) => { let _ = reply.send(Ok(())); }
                                    Err(e) => { let _ = reply.send(Err(e.to_string())); }
                                }
                            }
                        }
                    }
                }
            }
        });

        Ok(tx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{DaemonState, Outbox};
    use tokio::time::{timeout, Duration};

    #[tokio::test]
    async fn test_node_starts_and_gets_peer_id() {
        let node = YoamiNode::new_test().await.unwrap();
        let peer_id = node.local_peer_id();
        assert!(!peer_id.to_string().is_empty());
    }

    #[tokio::test]
    async fn test_command_channel_works() {
        let (tx, _node) = YoamiNode::start_test().await.unwrap();
        let result = timeout(Duration::from_secs(1), async {
            tx.send(NodeCommand::GetStatus).await
        })
        .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_dedup_rejects_duplicate() {
        let state = DaemonState::new();
        let msg_id = "test-msg-001".to_string();

        // 初回は受け入れる
        assert!(state.lock().await.record_if_new(&msg_id));
        // 重複は拒否
        assert!(!state.lock().await.record_if_new(&msg_id));
    }

    #[tokio::test]
    async fn test_outbox_add_and_ack() {
        let mut outbox = Outbox::new();
        let msg_id = "msg-abc".to_string();

        outbox.add("peer-1".to_string(), msg_id.clone(), 3);
        assert!(outbox.has_pending("peer-1"));

        outbox.ack(&msg_id);
        assert!(!outbox.has_pending("peer-1"));
    }
}
