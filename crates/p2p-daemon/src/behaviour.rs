//! Combined `NetworkBehaviour` for Yoami Phase 1/2a/3.

use libp2p::{dcutr, gossipsub, identify, mdns, ping, relay, swarm::NetworkBehaviour};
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
    pub relay_client: relay::client::Behaviour,
    pub dcutr: dcutr::Behaviour,
}
