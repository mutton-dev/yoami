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
}
