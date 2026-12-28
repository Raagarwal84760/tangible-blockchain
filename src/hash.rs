
use sha2::{Digest, Sha256};

use crate::block::BlockHeader;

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

/// Calculate a deterministic block-header hash.
pub fn hash_block_header(header: &BlockHeader) -> [u8; 32] {
    let mut data = Vec::new();

    data.extend_from_slice(b"TANGIBLE_BLOCK_HEADER_V1");
    data.extend_from_slice(&header.version.to_le_bytes());
    data.extend_from_slice(&header.height.to_le_bytes());
    data.extend_from_slice(&header.previous_hash);
    data.extend_from_slice(&header.transaction_root);
    data.extend_from_slice(&header.state_root);
    data.extend_from_slice(&header.timestamp.to_le_bytes());
    data.extend_from_slice(&header.difficulty_target);
    data.extend_from_slice(&header.nonce.to_le_bytes());

    sha256(&data)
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
}
