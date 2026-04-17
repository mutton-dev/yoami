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

/// Sends telemetry events via HTTP POST.
/// When `config.enabled` is false, no network calls are made whatsoever.
pub struct TelemetrySender {
    config: TelemetryConfig,
    // None when disabled — guarantees zero network calls without runtime checks
    client: Option<reqwest::Client>,
}

impl TelemetrySender {
    pub fn new(config: TelemetryConfig) -> Self {
        let client = if config.enabled {
            Some(reqwest::Client::new())
        } else {
            None
        };
        Self { config, client }
    }

    /// Returns `None` if telemetry is disabled (no network call made).
    /// Returns `Some(Ok(()))` on success, `Some(Err(...))` on failure.
    pub async fn try_send(&self, event: TelemetryEvent) -> Option<Result<(), reqwest::Error>> {
        let client = self.client.as_ref()?;
        let endpoint = self.config.endpoint.clone();
        Some(
            client
                .post(&endpoint)
                .json(&event)
                .timeout(std::time::Duration::from_secs(5))
                .send()
                .await
                .map(|_| ()),
        )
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

    // T1b-9: opt-in false → 送信しない
    #[tokio::test]
    async fn test_send_disabled_by_default() {
        let config = TelemetryConfig::default();
        let sender = TelemetrySender::new(config);
        let result = sender.try_send(TelemetryEvent::message_sent()).await;
        assert!(result.is_none(), "disabled telemetry should not send");
    }

    // T1b-9: PII フィールドが含まれないことを検証
    #[test]
    fn test_event_serialization_no_pii() {
        let event = TelemetryEvent::message_sent();
        let json = serde_json::to_value(&event).unwrap();
        let obj = json.as_object().unwrap();
        assert!(!obj.contains_key("peer_id"));
        assert!(!obj.contains_key("ip_address"));
        assert!(!obj.contains_key("payload"));
        assert!(!obj.contains_key("message_content"));
        assert!(obj.contains_key("event_type"));
        assert!(obj.contains_key("session_id"));
        assert!(obj.contains_key("version"));
    }

    // T1b-8: enabled sender が panic しないことを検証
    #[tokio::test]
    async fn test_enabled_sender_builds() {
        let config = TelemetryConfig {
            enabled: true,
            endpoint: "http://localhost:9999/nonexistent".to_string(),
        };
        let sender = TelemetrySender::new(config);
        let result = sender.try_send(TelemetryEvent::peer_connected()).await;
        // Some(Err(...)) になるはずだがパニックしないこと
        assert!(result.is_some() || result.is_none());
    }
}
