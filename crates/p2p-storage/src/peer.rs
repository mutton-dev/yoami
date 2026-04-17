use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AllowlistStatus {
    Approved,
    Blocked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerInfo {
    pub peer_id: String,
    pub name: String,
    pub addr: String,
    pub fingerprint: String,
    pub status: AllowlistStatus,
}

pub struct InMemoryAllowlistStore {
    peers: HashMap<String, PeerInfo>,
}

impl InMemoryAllowlistStore {
    pub fn new() -> Self {
        Self {
            peers: HashMap::new(),
        }
    }

    pub fn add(&mut self, peer: PeerInfo) {
        self.peers.insert(peer.peer_id.clone(), peer);
    }

    pub fn get(&self, peer_id: &str) -> Option<&PeerInfo> {
        self.peers.get(peer_id)
    }

    pub fn block(&mut self, peer_id: &str) {
        if let Some(p) = self.peers.get_mut(peer_id) {
            p.status = AllowlistStatus::Blocked;
        }
    }

    pub fn is_allowed(&self, peer_id: &str) -> bool {
        self.peers
            .get(peer_id)
            .map(|p| p.status == AllowlistStatus::Approved)
            .unwrap_or(false)
    }

    pub fn list(&self) -> Vec<&PeerInfo> {
        self.peers.values().collect()
    }

    pub fn list_approved(&self) -> Vec<&PeerInfo> {
        self.peers
            .values()
            .filter(|p| p.status == AllowlistStatus::Approved)
            .collect()
    }
}

impl Default for InMemoryAllowlistStore {
    fn default() -> Self {
        Self::new()
    }
}
