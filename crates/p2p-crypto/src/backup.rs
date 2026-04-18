use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Key, Nonce,
};
use pbkdf2::pbkdf2_hmac;
use rand::RngCore;
use sha2::Sha256;

const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const KEY_LEN: usize = 32;
const PBKDF2_ITERS: u32 = 600_000;

/// Encrypt keystore bytes with a password.
/// Output format: salt (16) || nonce (12) || ciphertext
pub fn encrypt_keystore(data: &[u8], password: &str) -> Vec<u8> {
    let mut salt = [0u8; SALT_LEN];
    let mut nonce_bytes = [0u8; NONCE_LEN];
    rand::thread_rng().fill_bytes(&mut salt);
    rand::thread_rng().fill_bytes(&mut nonce_bytes);

    let key = derive_key(password, &salt);
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key));
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, data)
        .expect("AES-GCM encryption failed");

    let mut out = Vec::with_capacity(SALT_LEN + NONCE_LEN + ciphertext.len());
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    out
}

/// Decrypt a blob produced by `encrypt_keystore`.
pub fn decrypt_keystore(blob: &[u8], password: &str) -> Result<Vec<u8>, &'static str> {
    if blob.len() < SALT_LEN + NONCE_LEN + 16 {
        return Err("blob too short");
    }
    let (salt, rest) = blob.split_at(SALT_LEN);
    let (nonce_bytes, ciphertext) = rest.split_at(NONCE_LEN);

    let key = derive_key(password, salt);
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key));
    let nonce = Nonce::from_slice(nonce_bytes);

    cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| "decryption failed — wrong password or corrupted data")
}

fn derive_key(password: &str, salt: &[u8]) -> [u8; KEY_LEN] {
    let mut key = [0u8; KEY_LEN];
    pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, PBKDF2_ITERS, &mut key);
    key
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let data = b"super secret keystore contents 12345";
        let password = "correct-horse-battery-staple";

        let blob = encrypt_keystore(data, password);
        let recovered = decrypt_keystore(&blob, password).unwrap();
        assert_eq!(recovered, data);
    }

    #[test]
    fn test_wrong_password_fails() {
        let data = b"secret data";
        let blob = encrypt_keystore(data, "right-password");
        let result = decrypt_keystore(&blob, "wrong-password");
        assert!(result.is_err());
    }

    #[test]
    fn test_blob_too_short_fails() {
        let result = decrypt_keystore(&[0u8; 10], "password");
        assert!(result.is_err());
    }

    #[test]
    fn test_different_calls_produce_different_ciphertext() {
        let data = b"same data";
        let pass = "same-password";
        let blob1 = encrypt_keystore(data, pass);
        let blob2 = encrypt_keystore(data, pass);
        // salt and nonce are random, so blobs differ
        assert_ne!(blob1, blob2);
        // but both decrypt correctly
        assert_eq!(decrypt_keystore(&blob1, pass).unwrap(), data);
        assert_eq!(decrypt_keystore(&blob2, pass).unwrap(), data);
    }
}
