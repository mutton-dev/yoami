pub mod peer;
pub mod sqlite;

pub use peer::{AllowlistStatus, InMemoryAllowlistStore, PeerInfo};
pub use sqlite::{
    allowlist::SqliteAllowlistStore,
    inbox::{InboxMessage, SqliteInbox},
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_get_peer() {
        let mut store = InMemoryAllowlistStore::new();
        let peer = PeerInfo {
            peer_id: "peer-abc".to_string(),
            name: "alice".to_string(),
            addr: "/ip4/192.168.1.10/tcp/5000".to_string(),
            fingerprint: "alpha-bravo-charlie-delta".to_string(),
            status: AllowlistStatus::Approved,
        };
        store.add(peer.clone());
        assert_eq!(store.get("peer-abc").unwrap().name, "alice");
    }

    #[test]
    fn test_block_peer() {
        let mut store = InMemoryAllowlistStore::new();
        store.add(PeerInfo {
            peer_id: "peer-xyz".to_string(),
            name: "bob".to_string(),
            addr: "".to_string(),
            fingerprint: "".to_string(),
            status: AllowlistStatus::Approved,
        });
        store.block("peer-xyz");
        assert_eq!(
            store.get("peer-xyz").unwrap().status,
            AllowlistStatus::Blocked
        );
    }

    #[test]
    fn test_is_allowed() {
        let mut store = InMemoryAllowlistStore::new();
        assert!(!store.is_allowed("unknown-peer"));
        store.add(PeerInfo {
            peer_id: "peer-ok".to_string(),
            name: "carol".to_string(),
            addr: "".to_string(),
            fingerprint: "".to_string(),
            status: AllowlistStatus::Approved,
        });
        assert!(store.is_allowed("peer-ok"));
    }

    #[test]
    fn test_list_peers() {
        let mut store = InMemoryAllowlistStore::new();
        store.add(PeerInfo {
            peer_id: "p1".to_string(),
            name: "a".to_string(),
            addr: "".to_string(),
            fingerprint: "".to_string(),
            status: AllowlistStatus::Approved,
        });
        store.add(PeerInfo {
            peer_id: "p2".to_string(),
            name: "b".to_string(),
            addr: "".to_string(),
            fingerprint: "".to_string(),
            status: AllowlistStatus::Blocked,
        });
        assert_eq!(store.list().len(), 2);
        assert_eq!(store.list_approved().len(), 1);
    }
}
