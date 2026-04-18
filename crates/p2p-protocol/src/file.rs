use serde::{Deserialize, Serialize};

pub const MAX_FILE_SIZE: u64 = 100 * 1024 * 1024; // 100 MiB
pub const CHUNK_SIZE: usize = 256 * 1024; // 256 KiB

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileOffer {
    pub offer_id: String,
    pub from_peer_id: String,
    pub file_name: String,
    pub file_size: u64,
    pub total_chunks: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChunk {
    pub offer_id: String,
    pub chunk_index: u64,
    #[serde(with = "base64_bytes")]
    pub data: Vec<u8>,
    pub chunk_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileAccept {
    pub offer_id: String,
    pub from_peer_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, thiserror::Error)]
pub enum FileTransferError {
    #[error("file too large: {size} bytes, max {max} bytes")]
    FileTooLarge { size: u64, max: u64 },
    #[error("chunk hash mismatch at index {chunk_index}")]
    ChunkHashMismatch { chunk_index: u64 },
    #[error("total file hash mismatch")]
    TotalHashMismatch,
    #[error("offer not found: {offer_id}")]
    OfferNotFound { offer_id: String },
}

mod base64_bytes {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(bytes: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&STANDARD.encode(bytes))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        let s = String::deserialize(d)?;
        STANDARD.decode(s).map_err(serde::de::Error::custom)
    }
}
