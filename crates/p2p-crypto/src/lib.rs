//! p2p-crypto: Ed25519 keypair, JSON signing, and fingerprinting.
//!
//! NOTE: Noise XX handshake is intentionally NOT implemented here.
//! libp2p handles Noise XX directly in the swarm layer (see T5/SwarmBuilder).
//! This crate owns Ed25519 identity keys and application-layer message signing.

pub mod backup;
pub mod fingerprint;
pub mod json_sign;
pub mod keypair;
pub mod keystore;
pub mod rotation;

pub use keypair::{CryptoError, Keypair, PublicKey, Signature};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keypair_generation() {
        let kp = Keypair::generate();
        assert_eq!(kp.public().as_bytes().len(), 32);
    }

    #[test]
    fn test_sign_and_verify() {
        let kp = Keypair::generate();
        let msg = b"hello yoami";
        let sig = kp.sign(msg);
        assert!(kp.public().verify(msg, &sig).is_ok());
    }

    #[test]
    fn test_sign_tampered_fails() {
        let kp = Keypair::generate();
        let sig = kp.sign(b"original");
        assert!(kp.public().verify(b"tampered", &sig).is_err());
    }

    #[test]
    fn test_fingerprint_words() {
        let kp = Keypair::generate();
        let words = kp.public().to_fingerprint_words();
        assert_eq!(words.split('-').count(), 4);
    }

    #[test]
    fn test_canonical_json_sign() {
        let kp = Keypair::generate();
        let json = serde_json::json!({"b": 2, "a": 1});
        let sig = kp.sign_json(&json).unwrap();
        assert!(kp.public().verify_json(&json, &sig).is_ok());
    }
}
