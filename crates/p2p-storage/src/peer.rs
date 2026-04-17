use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AllowlistStatus {
    Pending,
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

    pub fn add_pending(&mut self, peer: PeerInfo) {
        let mut p = peer;
        p.status = AllowlistStatus::Pending;
        self.peers.insert(p.peer_id.clone(), p);
    }

    /// Promote a pending peer to approved. Returns false if peer is not pending.
    pub fn approve(&mut self, peer_id: &str) -> bool {
        if let Some(p) = self.peers.get_mut(peer_id) {
            if p.status == AllowlistStatus::Pending {
                p.status = AllowlistStatus::Approved;
                return true;
            }
        }
        false
    }

    pub fn is_approved(&self, peer_id: &str) -> bool {
        self.is_allowed(peer_id)
    }

    pub fn list_pending(&self) -> Vec<&PeerInfo> {
        self.peers
            .values()
            .filter(|p| p.status == AllowlistStatus::Pending)
            .collect()
    }
}

impl Default for InMemoryAllowlistStore {
    fn default() -> Self {
        Self::new()
    }
}
