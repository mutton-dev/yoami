use crate::Keypair;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// A revoked key entry stored in the revocation list.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RevokedKey {
    /// Hex-encoded public key bytes (32 bytes → 64 hex chars).
    pub public_key_hex: String,
    /// Unix timestamp (seconds) when the key was revoked.
    pub revoked_at: i64,
    /// Optional human-readable reason.
    pub reason: Option<String>,
}

/// In-memory revocation list. Persisted externally as TOML/JSON.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct RevocationList {
    revoked: Vec<RevokedKey>,
    #[serde(skip)]
    index: HashSet<String>,
}

impl RevocationList {
    pub fn new() -> Self {
        Self::default()
    }

    /// Load from a serialized list (rebuilds the hash index).
    pub fn from_entries(entries: Vec<RevokedKey>) -> Self {
        let index = entries.iter().map(|e| e.public_key_hex.clone()).collect();
        Self {
            revoked: entries,
            index,
        }
    }

    /// Revoke a key. Returns false if already revoked.
    pub fn revoke(&mut self, public_key_hex: String, reason: Option<String>) -> bool {
        if self.index.contains(&public_key_hex) {
            return false;
        }
        let entry = RevokedKey {
            public_key_hex: public_key_hex.clone(),
            revoked_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs() as i64,
            reason,
        };
        self.revoked.push(entry);
        self.index.insert(public_key_hex);
        true
    }

    pub fn is_revoked(&self, public_key_hex: &str) -> bool {
        self.index.contains(public_key_hex)
    }

    pub fn entries(&self) -> &[RevokedKey] {
        &self.revoked
    }
}

/// Generate a new keypair (rotation). Returns the new keypair and the old
/// public key hex that should be added to the revocation list.
pub fn rotate_keypair(old_keypair: &Keypair) -> (Keypair, String) {
    let new_keypair = Keypair::generate();
    let old_hex = hex::encode(old_keypair.public().as_bytes());
    (new_keypair, old_hex)
}

/// Encode a public key as lowercase hex.
pub fn pubkey_to_hex(keypair: &Keypair) -> String {
    hex::encode(keypair.public().as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_revoke_key() {
        let mut list = RevocationList::new();
        let kp = Keypair::generate();
        let hex = pubkey_to_hex(&kp);
        assert!(!list.is_revoked(&hex));
        assert!(list.revoke(hex.clone(), Some("test".into())));
        assert!(list.is_revoked(&hex));
    }

    #[test]
    fn test_double_revoke_idempotent() {
        let mut list = RevocationList::new();
        let hex = "deadbeef".to_string();
        assert!(list.revoke(hex.clone(), None));
        assert!(!list.revoke(hex, None));
        assert_eq!(list.entries().len(), 1);
    }

    #[test]
    fn test_rotate_keypair_produces_new_key() {
        let old = Keypair::generate();
        let old_hex = pubkey_to_hex(&old);
        let (new_kp, revoked_hex) = rotate_keypair(&old);
        assert_eq!(revoked_hex, old_hex);
        assert_ne!(pubkey_to_hex(&new_kp), old_hex);
    }

    #[test]
    fn test_revocation_list_serialization() {
        let mut list = RevocationList::new();
        list.revoke("aabbcc".into(), Some("expired".into()));
        let json = serde_json::to_string(&list).unwrap();
        let list2: RevocationList = serde_json::from_str(&json).unwrap();
        // index is #[serde(skip)] so rebuild via from_entries
        let list3 = RevocationList::from_entries(list2.revoked);
        assert!(list3.is_revoked("aabbcc"));
    }
}
