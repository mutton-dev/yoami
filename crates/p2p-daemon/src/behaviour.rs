//! Combined `NetworkBehaviour` for Yoami Phase 1.
//!
//! For Phase 1 we only need:
//! - `identify`: peer identity / protocol version negotiation
//! - `ping`: keepalive + liveness check
//!
//! Phase 1 message exchange will sit on top of this in T6 via
//! `request_response`; the codec types below are kept here so T6 can plug in
//! without reshaping the actor.

use libp2p::{identify, mdns, ping, swarm::NetworkBehaviour};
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
}
