//! External control commands sent to the Yoami node actor.

use libp2p::{Multiaddr, PeerId};
use p2p_protocol::Message;
use tokio::sync::oneshot;

#[derive(Debug)]
pub enum NodeCommand {
    /// Send an application-layer message to a peer via request-response.
    SendMessage {
        to: PeerId,
        message: Box<Message>,
        reply: oneshot::Sender<Result<(), String>>,
    },
    /// Log current status (connected peer count etc).
    GetStatus,
    /// Dial a peer at a known address.
    AddPeer { peer_id: PeerId, addr: Multiaddr },
    /// Stop the actor loop.
    Shutdown,
    /// Approve a pending peer.
    ApprovePeer {
        peer_id: String,
        reply: oneshot::Sender<Result<(), String>>,
    },
    /// List all pending peers.
    ListPendingPeers { reply: oneshot::Sender<Vec<String>> },
    /// Join a gossipsub channel.
    ChannelJoin {
        name: String,
        reply: oneshot::Sender<Result<(), String>>,
    },
    /// Leave a gossipsub channel.
    ChannelLeave {
        name: String,
        reply: oneshot::Sender<Result<(), String>>,
    },
    /// Publish a message to a gossipsub channel.
    ChannelSend {
        name: String,
        message: String,
        reply: oneshot::Sender<Result<(), String>>,
    },
    /// List currently joined channels.
    ChannelList { reply: oneshot::Sender<Vec<String>> },
    /// Dial a relay server and reserve a slot (Circuit Relay v2).
    RelayConnect {
        relay_addr: Multiaddr,
        reply: oneshot::Sender<Result<(), String>>,
    },
}
