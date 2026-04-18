//! Gossipsub channel support for Yoami Phase 2a.

use libp2p::gossipsub;
use std::collections::HashSet;

pub struct ChannelManager {
    subscribed: HashSet<String>,
}

impl ChannelManager {
    pub fn new() -> Self {
        Self {
            subscribed: HashSet::new(),
        }
    }

    pub fn join(&mut self, name: &str) -> bool {
        self.subscribed.insert(name.to_string())
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.subscribed.remove(name)
    }

    pub fn is_joined(&self, name: &str) -> bool {
        self.subscribed.contains(name)
    }

    pub fn list(&self) -> Vec<String> {
        let mut v: Vec<String> = self.subscribed.iter().cloned().collect();
        v.sort();
        v
    }

    pub fn topic(name: &str) -> gossipsub::IdentTopic {
        gossipsub::IdentTopic::new(format!("yoami/channel/{}", name))
    }
}

impl Default for ChannelManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_channel_join_leave() {
        let mut mgr = ChannelManager::new();
        assert!(!mgr.is_joined("general"));
        assert!(mgr.join("general"));
        assert!(mgr.is_joined("general"));
        assert!(mgr.leave("general"));
        assert!(!mgr.is_joined("general"));
    }

    #[test]
    fn test_channel_topic_format() {
        let t = ChannelManager::topic("general");
        assert!(t.to_string().contains("yoami/channel/general"));
    }

    #[test]
    fn test_channel_list_sorted() {
        let mut mgr = ChannelManager::new();
        mgr.join("zebra");
        mgr.join("alpha");
        mgr.join("beta");
        assert_eq!(mgr.list(), vec!["alpha", "beta", "zebra"]);
    }

    #[test]
    fn test_double_join_idempotent() {
        let mut mgr = ChannelManager::new();
        assert!(mgr.join("general"));
        assert!(!mgr.join("general")); // 2回目は false
        assert_eq!(mgr.list().len(), 1);
    }
}
