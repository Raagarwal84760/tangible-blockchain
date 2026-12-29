
use crate::pow::verify_pow;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MiningResult {
    pub nonce: u64,
    pub attempts: u64,
}

pub fn mine(
    header_data: &[u8],
    difficulty_target: &[u8; 32],
    max_attempts: u64,
) -> Option<MiningResult> {
    let mut nonce = 0u64;
    let mut attempts = 0u64;

    while attempts < max_attempts {
        if verify_pow(header_data, nonce, difficulty_target) {
            return Some(MiningResult {
                nonce,
                attempts: attempts + 1,
            });
        }

        nonce = nonce.checked_add(1)?;
        attempts += 1;
    }

    None
}
