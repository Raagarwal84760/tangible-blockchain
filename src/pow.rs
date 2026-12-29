
use crate::hash::sha256;

/// Calculate a Proof-of-Work hash.
pub fn calculate_pow_hash(
    header_data: &[u8],
    nonce: u64,
) -> [u8; 32] {
    let mut data = Vec::new();

    data.extend_from_slice(b"TANGIBLE_POW_V1");
    data.extend_from_slice(header_data);
    data.extend_from_slice(&nonce.to_le_bytes());

    sha256(&data)
}

/// Check whether a hash satisfies the target.
/// Hash and target use big-endian byte ordering.
pub fn meets_target(
    hash: &[u8; 32],
    target: &[u8; 32],
) -> bool {
    hash <= target
}

/// Search for a valid nonce.
/// Returns None if no valid nonce is found within max_attempts.
pub fn mine_nonce(
    header_data: &[u8],
    target: &[u8; 32],
    start_nonce: u64,
    max_attempts: u64,
) -> Option<u64> {
    for offset in 0..max_attempts {
        let nonce = start_nonce.checked_add(offset)?;

        let hash = calculate_pow_hash(
            header_data,
            nonce,
        );

        if meets_target(&hash, target) {
            return Some(nonce);
        }
    }

    None
}

/// Verify a previously mined block nonce.
pub fn verify_pow(
    header_data: &[u8],
    nonce: u64,
    target: &[u8; 32],
) -> bool {
    let hash = calculate_pow_hash(
        header_data,
        nonce,
    );

    meets_target(&hash, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_target_accepts_hash() {
        let hash = [0u8; 32];
        let target = [0xffu8; 32];

        assert!(meets_target(&hash, &target));
    }

    #[test]
    fn hard_target_rejects_hash() {
        let hash = [0xffu8; 32];
        let target = [0u8; 32];

        assert!(!meets_target(&hash, &target));
    }

    #[test]
    fn mining_finds_nonce_for_easy_target() {
        let target = [0xffu8; 32];

        let nonce = mine_nonce(
            b"tangible test block",
            &target,
            0,
            10,
        );

        assert!(nonce.is_some());
    }

    #[test]
    fn valid_nonce_passes_verification() {
        let target = [0xffu8; 32];

        assert!(verify_pow(
            b"tangible test block",
            0,
            &target,
        ));
    }
}
