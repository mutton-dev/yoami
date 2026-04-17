use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde_json::Value;

use crate::keypair::{CryptoError, Keypair, PublicKey};

impl Keypair {
    /// Signs a JSON value using JCS (RFC 8785) canonicalization.
    /// Returns a base64url-encoded (no-pad) signature string.
    pub fn sign_json(&self, json: &Value) -> Result<String, CryptoError> {
        let canonical =
            serde_jcs::to_vec(json).map_err(|e| CryptoError::JsonError(e.to_string()))?;
        let sig = self.sign(&canonical);
        Ok(URL_SAFE_NO_PAD.encode(sig.0.to_bytes()))
    }
}

impl PublicKey {
    /// Verifies a base64url-encoded signature against a JSON value using JCS canonicalization.
    pub fn verify_json(&self, json: &Value, sig: &str) -> Result<(), CryptoError> {
        let sig_bytes = URL_SAFE_NO_PAD
            .decode(sig)
            .map_err(|e| CryptoError::Base64Error(e.to_string()))?;
        let sig_array: [u8; 64] = sig_bytes
            .try_into()
            .map_err(|_| CryptoError::Base64Error("invalid signature length".into()))?;
        let signature = crate::keypair::Signature(ed25519_dalek::Signature::from_bytes(&sig_array));
        let canonical =
            serde_jcs::to_vec(json).map_err(|e| CryptoError::JsonError(e.to_string()))?;
        self.verify(&canonical, &signature)
    }
}
