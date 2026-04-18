use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentCard {
    pub agent_id: String,
    pub name: String,
    pub peer_id: String,
    pub version: String,
    pub capabilities: Vec<String>,
    pub endpoint: Option<String>,
    pub registered_at: i64,
}

impl AgentCard {
    pub fn new(name: &str, peer_id: &str, version: &str, capabilities: Vec<String>) -> Self {
        Self {
            agent_id: uuid::Uuid::new_v4().to_string(),
            name: name.to_string(),
            peer_id: peer_id.to_string(),
            version: version.to_string(),
            capabilities,
            endpoint: None,
            registered_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs() as i64,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agent_card_serialization() {
        let card = AgentCard::new(
            "claude-agent",
            "12D3KooWTestPeer",
            "0.2.0",
            vec!["p2p_send".into(), "file_transfer".into()],
        );
        let json = serde_json::to_string(&card).unwrap();
        assert!(json.contains("claude-agent"));
        assert!(json.contains("12D3KooWTestPeer"));
    }

    #[test]
    fn test_agent_card_roundtrip() {
        let card = AgentCard {
            agent_id: "test-id".into(),
            name: "test-agent".into(),
            peer_id: "peer-123".into(),
            version: "0.2.0".into(),
            capabilities: vec!["p2p_send".into()],
            endpoint: Some("/ip4/1.2.3.4/tcp/4001".into()),
            registered_at: 1_713_400_000,
        };
        let json = serde_json::to_string(&card).unwrap();
        let decoded: AgentCard = serde_json::from_str(&json).unwrap();
        assert_eq!(card, decoded);
    }
}
