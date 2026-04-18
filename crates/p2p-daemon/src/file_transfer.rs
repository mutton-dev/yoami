use hex;
use p2p_protocol::file::{FileChunk, FileOffer, FileTransferError, CHUNK_SIZE, MAX_FILE_SIZE};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use uuid::Uuid;

type PendingEntry = (FileOffer, Vec<Option<Vec<u8>>>);

pub struct FileOfferStore {
    pending: HashMap<String, PendingEntry>,
}

impl Default for FileOfferStore {
    fn default() -> Self {
        Self::new()
    }
}

impl FileOfferStore {
    pub fn new() -> Self {
        Self {
            pending: HashMap::new(),
        }
    }

    pub fn check_file_size(size: u64) -> Result<(), FileTransferError> {
        if size > MAX_FILE_SIZE {
            return Err(FileTransferError::FileTooLarge {
                size,
                max: MAX_FILE_SIZE,
            });
        }
        Ok(())
    }

    pub fn prepare_offer(
        from_peer: &str,
        path: &str,
    ) -> Result<(FileOffer, Vec<FileChunk>), FileTransferError> {
        let data = std::fs::read(path).map_err(|_| FileTransferError::OfferNotFound {
            offer_id: path.to_string(),
        })?;

        Self::check_file_size(data.len() as u64)?;

        let file_name = std::path::Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        let sha256 = hex_sha256(&data);
        let offer_id = Uuid::new_v4().to_string();
        let total_chunks = data.chunks(CHUNK_SIZE).count() as u64;

        let offer = FileOffer {
            offer_id: offer_id.clone(),
            from_peer_id: from_peer.to_string(),
            file_name,
            file_size: data.len() as u64,
            total_chunks,
            sha256,
        };

        let chunks: Vec<FileChunk> = data
            .chunks(CHUNK_SIZE)
            .enumerate()
            .map(|(i, chunk_data)| FileChunk {
                offer_id: offer_id.clone(),
                chunk_index: i as u64,
                chunk_sha256: hex_sha256(chunk_data),
                data: chunk_data.to_vec(),
            })
            .collect();

        Ok((offer, chunks))
    }

    pub fn register_offer(&mut self, offer: FileOffer) {
        let total = offer.total_chunks as usize;
        self.pending
            .insert(offer.offer_id.clone(), (offer, vec![None; total]));
    }

    pub fn receive_chunk(&mut self, chunk: FileChunk) -> Result<bool, FileTransferError> {
        let entry = self.pending.get_mut(&chunk.offer_id).ok_or_else(|| {
            FileTransferError::OfferNotFound {
                offer_id: chunk.offer_id.clone(),
            }
        })?;

        let expected_sha = hex_sha256(&chunk.data);
        if expected_sha != chunk.chunk_sha256 {
            return Err(FileTransferError::ChunkHashMismatch {
                chunk_index: chunk.chunk_index,
            });
        }

        let idx = chunk.chunk_index as usize;
        entry.1[idx] = Some(chunk.data);

        let complete = entry.1.iter().all(|c| c.is_some());
        Ok(complete)
    }

    pub fn finalize(&mut self, offer_id: &str) -> Result<Vec<u8>, FileTransferError> {
        let (offer, chunks) =
            self.pending
                .get(offer_id)
                .ok_or_else(|| FileTransferError::OfferNotFound {
                    offer_id: offer_id.to_string(),
                })?;

        let mut data = Vec::with_capacity(offer.file_size as usize);
        for chunk in chunks {
            data.extend_from_slice(chunk.as_ref().ok_or_else(|| {
                FileTransferError::OfferNotFound {
                    offer_id: offer_id.to_string(),
                }
            })?);
        }

        let actual_sha = hex_sha256(&data);
        if actual_sha != offer.sha256 {
            return Err(FileTransferError::TotalHashMismatch);
        }

        self.pending.remove(offer_id);
        Ok(data)
    }

    pub fn list_offers(&self) -> Vec<&FileOffer> {
        self.pending.values().map(|(offer, _)| offer).collect()
    }
}

fn hex_sha256(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prepare_offer_creates_correct_chunks() {
        let mut tmp = std::env::temp_dir();
        tmp.push("yoami_test_offer_1mib.bin");
        let data: Vec<u8> = (0u8..=255).cycle().take(1024 * 1024).collect();
        std::fs::write(&tmp, &data).unwrap();

        let (offer, chunks) =
            FileOfferStore::prepare_offer("peer-a", tmp.to_str().unwrap()).unwrap();

        // 1 MiB / 256 KiB = 4 chunks
        assert_eq!(offer.total_chunks, 4);
        assert_eq!(chunks.len(), 4);
        assert_eq!(offer.file_size, 1024 * 1024);
        assert_eq!(offer.sha256, hex_sha256(&data));

        std::fs::remove_file(&tmp).ok();
    }

    #[test]
    fn test_chunk_sha256_verification() {
        let mut tmp = std::env::temp_dir();
        tmp.push("yoami_test_chunk_sha.bin");
        let data: Vec<u8> = vec![1u8; 256 * 1024];
        std::fs::write(&tmp, &data).unwrap();

        let (offer, mut chunks) =
            FileOfferStore::prepare_offer("peer-a", tmp.to_str().unwrap()).unwrap();

        // tamper before registering
        chunks[0].data[0] ^= 0xFF;

        let mut store = FileOfferStore::new();
        store.register_offer(offer);
        let result = store.receive_chunk(chunks.remove(0));
        assert!(matches!(
            result,
            Err(FileTransferError::ChunkHashMismatch { chunk_index: 0 })
        ));

        std::fs::remove_file(&tmp).ok();
    }

    #[test]
    fn test_file_reassembly_matches_original() {
        let mut tmp = std::env::temp_dir();
        tmp.push("yoami_test_reassembly.bin");
        // ~700 KiB → 3 chunks (256+256+188)
        let data: Vec<u8> = (0u8..=255).cycle().take(700 * 1024).collect();
        std::fs::write(&tmp, &data).unwrap();

        let (offer, chunks) =
            FileOfferStore::prepare_offer("peer-a", tmp.to_str().unwrap()).unwrap();
        let offer_id = offer.offer_id.clone();

        let mut store = FileOfferStore::new();
        store.register_offer(offer);

        for chunk in chunks {
            store.receive_chunk(chunk).unwrap();
        }

        let reassembled = store.finalize(&offer_id).unwrap();
        assert_eq!(reassembled, data);

        std::fs::remove_file(&tmp).ok();
    }

    #[test]
    fn test_file_too_large_rejected() {
        let size = 101 * 1024 * 1024u64; // 101 MiB
        let result = FileOfferStore::check_file_size(size);
        assert!(matches!(
            result,
            Err(FileTransferError::FileTooLarge { .. })
        ));

        // 100 MiB exactly should pass
        assert!(FileOfferStore::check_file_size(100 * 1024 * 1024).is_ok());
    }
}
