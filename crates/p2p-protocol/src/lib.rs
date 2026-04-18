//! p2p-protocol: Yoami wire format, signing, and validation.

pub mod a2a;
pub mod error;
pub mod file;
pub mod message;

pub use error::ProtocolError;
pub use message::{Message, MessageType, Payload};

#[cfg(test)]
mod tests {
    use super::*;
    use p2p_crypto::Keypair;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn now_secs() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64
    }

    #[test]
    fn test_message_roundtrip() {
        let kp = Keypair::generate();
        let msg = Message::new_text("peer-a", "peer-b", "hello", &kp).unwrap();
        let json = serde_json::to_string(&msg).unwrap();
        let decoded: Message = serde_json::from_str(&json).unwrap();
        assert_eq!(msg.message_id, decoded.message_id);
    }

    #[test]
    fn test_signature_valid() {
        let kp = Keypair::generate();
        let msg = Message::new_text("peer-a", "peer-b", "hello", &kp).unwrap();
        assert!(msg.verify_signature(&kp.public()).is_ok());
    }

    #[test]
    fn test_freshness_check() {
        let kp = Keypair::generate();
        let mut msg = Message::new_text("peer-a", "peer-b", "hello", &kp).unwrap();
        // 10分前に設定（±5分ウィンドウ外）
        msg.created_at = now_secs() - 600;
        assert!(msg.check_freshness().is_err());
    }

    #[test]
    fn test_message_size_limit() {
        let kp = Keypair::generate();
        let big_payload = "x".repeat(2 * 1024 * 1024); // 2 MiB
        let result = Message::new_text("a", "b", &big_payload, &kp);
        assert!(result.is_err());
    }
}
