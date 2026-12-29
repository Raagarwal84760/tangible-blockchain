
use crate::config::{
    DIFFICULTY_ADJUSTMENT_INTERVAL,
    TARGET_BLOCK_TIME,
};

/// Maximum allowed target (easiest possible difficulty).
pub const MAX_TARGET: [u8; 32] = [0xff; 32];

/// Expected time for one complete difficulty period.
pub fn expected_timespan() -> u64 {
    DIFFICULTY_ADJUSTMENT_INTERVAL * TARGET_BLOCK_TIME
}

/// Adjust a 256-bit target using the actual elapsed time.
/// Targets are represented as big-endian byte arrays.
pub fn calculate_next_target(
    previous_target: &[u8; 32],
    actual_elapsed_secs: u64,
) -> [u8; 32] {
    let expected = expected_timespan();

    let minimum = expected / 4;
    let maximum = expected.saturating_mul(4);

    let elapsed = actual_elapsed_secs
        .clamp(minimum, maximum);

    // Multiply the target by elapsed using a 35-byte
    // intermediate value to prevent 256-bit overflow.
    let mut product = [0u8; 35];
    let mut carry = 0u128;

    for i in (0..32).rev() {
        let value =
            previous_target[i] as u128 * elapsed as u128
            + carry;

        product[i + 3] = (value & 0xff) as u8;
        carry = value >> 8;
    }

    for i in (0..3).rev() {
        product[i] = (carry & 0xff) as u8;
        carry >>= 8;
    }

    // Divide the 35-byte product by expected timespan.
    let mut quotient = [0u8; 35];
    let mut remainder = 0u128;

    for i in 0..35 {
        let value = remainder * 256 + product[i] as u128;

        quotient[i] = (value / expected as u128) as u8;
        remainder = value % expected as u128;
    }

    // If the result exceeds 256 bits, cap it.
    if quotient[0] != 0
        || quotient[1] != 0
        || quotient[2] != 0
    {
        return MAX_TARGET;
    }

    let mut next_target = [0u8; 32];
    next_target.copy_from_slice(&quotient[3..35]);

    next_target
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expected_timespan_is_correct() {
        assert_eq!(
            expected_timespan(),
            1_209_600
        );
    }

    #[test]
    fn maximum_target_stays_maximum() {
        let next = calculate_next_target(
            &MAX_TARGET,
            expected_timespan(),
        );

        assert_eq!(next, MAX_TARGET);
    }

    #[test]
    fn faster_blocks_make_target_smaller() {
        let previous = [0x7fu8; 32];

        let next = calculate_next_target(
            &previous,
            expected_timespan() / 2,
        );

        assert!(next < previous);
    }

    #[test]
    fn slower_blocks_make_target_larger() {
        let previous = [0x3fu8; 32];

        let next = calculate_next_target(
            &previous,
            expected_timespan() * 2,
        );

        assert!(next > previous);
    }
}
