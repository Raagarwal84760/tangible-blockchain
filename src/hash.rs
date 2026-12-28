
use sha2::{Digest, Sha256};

/// Calculate a SHA-256 hash.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);

    let result = hasher.finalize();

    let mut hash = [0u8; 32];
    hash.copy_from_slice(&result);

    hash
}

/// Convert a 256-bit hash into hexadecimal text.
pub fn to_hex(hash: &[u8; 32]) -> String {
    hash.iter()
        .map(|byte| format!("{:02x}", byte))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_test() {
        let hash = sha256(b"abc");

        assert_eq!(
            to_hex(&hash),
            "ba7816bf8f01cfea414140de5dae2223\
             b00361a396177a9cb410ff61f20015ad"
                .replace(' ', "")
                .replace('\n', "")
        );
    }
}
