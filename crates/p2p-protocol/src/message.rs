use crate::error::ProtocolError;
use p2p_crypto::{Keypair, PublicKey};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const MAX_TEXT_BYTES: usize = 1024 * 1024; // 1 MiB
const FRESHNESS_WINDOW_SECS: i64 = 300; // ±5 minutes

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MessageType {
    Text,
    Ack,
    File,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payload {
    pub text: Option<String>,
    pub file_name: Option<String>,
    pub file_hash: Option<String>,
    pub ack_message_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub message_id: String,
    pub message_type: MessageType,
    pub from_peer_id: String,
    pub to_peer_id: String,
    pub created_at: i64,
    pub payload: Payload,
    pub signature: String,
}

impl Message {
    pub fn new_text(
        from: &str,
        to: &str,
        text: &str,
        keypair: &Keypair,
    ) -> Result<Self, ProtocolError> {
        if text.len() > MAX_TEXT_BYTES {
            return Err(ProtocolError::MessageTooLarge);
        }
        let created_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;

        let mut msg = Message {
            message_id: Uuid::new_v4().to_string(),
            message_type: MessageType::Text,
            from_peer_id: from.to_string(),
            to_peer_id: to.to_string(),
            created_at,
            payload: Payload {
                text: Some(text.to_string()),
                file_name: None,
                file_hash: None,
                ack_message_id: None,
            },
            signature: String::new(),
        };

        msg.signature = keypair
            .sign_json(&signable_value(&msg)?)
            .map_err(|e| ProtocolError::CryptoError(e.to_string()))?;

        Ok(msg)
    }

    pub fn verify_signature(&self, public_key: &PublicKey) -> Result<(), ProtocolError> {
        public_key
            .verify_json(&signable_value(self)?, &self.signature)
            .map_err(|e| ProtocolError::InvalidSignature(e.to_string()))
    }

    pub fn check_freshness(&self) -> Result<(), ProtocolError> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let age_secs = (now - self.created_at).abs();
        if age_secs > FRESHNESS_WINDOW_SECS {
            return Err(ProtocolError::StaleMessage { age_secs });
        }
        Ok(())
    }
}

/// Produces the JSON value to sign/verify (all fields except `signature`).
fn signable_value(msg: &Message) -> Result<serde_json::Value, ProtocolError> {
    let mut v = serde_json::to_value(msg)?;
    v.as_object_mut().unwrap().remove("signature");
    Ok(v)
}
