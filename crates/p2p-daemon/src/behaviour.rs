//! Combined `NetworkBehaviour` for Yoami Phase 1/2a.

use libp2p::{gossipsub, identify, mdns, ping, swarm::NetworkBehaviour};
use p2p_protocol::Message;
use serde::{Deserialize, Serialize};

/// Wire type for outgoing messages over request-response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YoamiRequest(pub Message);

/// Wire type for request-response acknowledgements.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YoamiResponse(pub bool);

#[derive(NetworkBehaviour)]
pub struct YoamiBehaviour {
    pub identify: identify::Behaviour,
    pub ping: ping::Behaviour,
    pub mdns: mdns::tokio::Behaviour,
    pub gossipsub: gossipsub::Behaviour,
}
