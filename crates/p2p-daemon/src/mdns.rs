//! mDNS-based LAN peer discovery for Yoami Phase 1b.
//!
//! Wraps `libp2p::mdns` events into a simple `DiscoveredPeer` value that the
//! daemon actor can push into the pending-approval queue (US-1b-1).

use serde::{Deserialize, Serialize};

/// A peer discovered via mDNS.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoveredPeer {
    pub peer_id: String,
    pub addrs: Vec<String>,
    pub version: String,
}

/// Config for the Yoami mDNS service advertisement.
#[derive(Debug, Clone)]
pub struct YoamiMdnsConfig {
    pub service_name: String,
    pub version: String,
}

impl Default for YoamiMdnsConfig {
    fn default() -> Self {
        Self {
            service_name: "_yoami._tcp.local.".to_string(),
            version: "0.1.0".to_string(),
        }
    }
}

/// Convert a `libp2p::mdns` discovery event into a `DiscoveredPeer`.
pub fn process_discovered(
    peer_id: libp2p::PeerId,
    addrs: impl Iterator<Item = libp2p::Multiaddr>,
) -> DiscoveredPeer {
    DiscoveredPeer {
        peer_id: peer_id.to_string(),
        addrs: addrs.map(|a| a.to_string()).collect(),
        version: "0.1.0".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_discovered_peer_info_construction() {
        let info = DiscoveredPeer {
            peer_id: "12D3KooW...".to_string(),
            addrs: vec!["/ip4/192.168.1.10/tcp/5000".to_string()],
            version: "0.1.0".to_string(),
        };
        assert_eq!(info.version, "0.1.0");
        assert!(!info.addrs.is_empty());
    }

    #[test]
    fn test_mdns_config_service_name() {
        let config = YoamiMdnsConfig::default();
        assert_eq!(config.service_name, "_yoami._tcp.local.");
    }

    #[test]
    fn test_mdns_config_version_default() {
        let config = YoamiMdnsConfig::default();
        assert_eq!(config.version, "0.1.0");
    }

    #[test]
    fn test_process_discovered_maps_fields() {
        use libp2p::identity::Keypair;
        let kp = Keypair::generate_ed25519();
        let peer_id = kp.public().to_peer_id();
        let addr: libp2p::Multiaddr = "/ip4/192.168.1.10/tcp/5000".parse().unwrap();

        let discovered = process_discovered(peer_id, std::iter::once(addr));
        assert_eq!(discovered.peer_id, peer_id.to_string());
        assert_eq!(discovered.addrs.len(), 1);
        assert_eq!(discovered.version, "0.1.0");
    }
}
