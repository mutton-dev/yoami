use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Configuration for opt-in telemetry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryConfig {
    pub enabled: bool,
    pub endpoint: String,
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            endpoint: "https://telemetry.yoami.dev/v1/events".to_string(),
        }
    }
}

/// Anonymous telemetry event — NO PII (no peer_id, IP, payload).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryEvent {
    pub event_type: String,
    pub session_id: String,
    pub version: String,
    pub timestamp: i64,
}

impl TelemetryEvent {
    pub fn message_sent() -> Self {
        Self::new("message_sent")
    }

    pub fn peer_connected() -> Self {
        Self::new("peer_connected")
    }

    fn new(event_type: &str) -> Self {
        Self {
            event_type: event_type.to_string(),
            session_id: Uuid::new_v4().to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            timestamp: std::time::SystemTime::now()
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
    fn test_telemetry_disabled_by_default() {
        let config = TelemetryConfig::default();
        assert!(!config.enabled);
    }

    #[test]
    fn test_telemetry_event_no_pii() {
        let event = TelemetryEvent::message_sent();
        let json = serde_json::to_string(&event).unwrap();
        assert!(!json.contains("peer_id"));
        assert!(!json.contains("ip"));
        assert!(!json.contains("payload"));
    }

    #[test]
    fn test_telemetry_event_fields() {
        let event = TelemetryEvent::message_sent();
        assert_eq!(event.event_type, "message_sent");
        assert!(!event.session_id.is_empty());
    }

    #[test]
    fn test_telemetry_event_timestamp() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let event = TelemetryEvent::peer_connected();
        assert!(event.timestamp >= now - 1 && event.timestamp <= now + 1);
    }
}
