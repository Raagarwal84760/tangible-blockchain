
use sha2::{Digest, Sha256};

use crate::block::BlockHeader;
use crate::pow::calculate_pow_hash;

/// Calculate a SHA-256 hash.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let result = Sha256::digest(data);
    let mut hash = [0u8; 32];
    hash.copy_from_slice(&result);
    hash
}

/// Convert a hash into hexadecimal text.
pub fn to_hex(hash: &[u8; 32]) -> String {
    hash.iter()
        .map(|byte| format!("{:02x}", byte))
        .collect()
}

/// Canonical block-header serialization, excluding nonce.
/// The nonce is appended by the Proof-of-Work function.
pub fn serialize_block_header(
    header: &BlockHeader,
) -> Vec<u8> {
    let mut data = Vec::new();

    data.extend_from_slice(&header.version.to_le_bytes());
    data.extend_from_slice(&header.height.to_le_bytes());
    data.extend_from_slice(&header.previous_hash);
    data.extend_from_slice(&header.transaction_root);
    data.extend_from_slice(&header.state_root);
    data.extend_from_slice(&header.timestamp.to_le_bytes());
    data.extend_from_slice(&header.difficulty_target);

    data
}

/// Calculate the canonical Proof-of-Work block hash.
pub fn hash_block_header(
    header: &BlockHeader,
) -> [u8; 32] {
    let header_data = serialize_block_header(header);

    calculate_pow_hash(
        &header_data,
        header.nonce,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_test() {
        let hash = sha256(b"abc");

        assert_eq!(
            to_hex(&hash),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn block_hash_changes_when_nonce_changes() {
        let header = BlockHeader {
            version: 1,
            height: 0,
            previous_hash: [0; 32],
            transaction_root: [0; 32],
            state_root: [0; 32],
            timestamp: 1,
            difficulty_target: [0xff; 32],
            nonce: 0,
        };

        let first = hash_block_header(&header);

        let mut changed = header.clone();
        changed.nonce = 1;

        assert_ne!(first, hash_block_header(&changed));
    }
}
