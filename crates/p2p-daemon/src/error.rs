//! Daemon-level error types.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DaemonError {
    #[error("failed to initialise transport: {0}")]
    TransportInit(String),

    #[error("failed to initialise behaviour: {0}")]
    BehaviourInit(String),

    #[error("invalid listen address: {0}")]
    InvalidAddr(String),

    #[error("failed to start listening: {0}")]
    Listen(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
