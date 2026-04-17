use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("message too large")]
    MessageTooLarge,
    #[error("invalid signature: {0}")]
    InvalidSignature(String),
    #[error("stale message: {age_secs}s old")]
    StaleMessage { age_secs: i64 },
    #[error("crypto error: {0}")]
    CryptoError(String),
    #[error("serialization error: {0}")]
    SerdeError(#[from] serde_json::Error),
}
