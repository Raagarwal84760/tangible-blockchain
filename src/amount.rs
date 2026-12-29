
/// Number of smallest units in one TANG.
pub const UNITS_PER_TANG: u64 = 100_000_000;

/// Convert whole TANG into the smallest units.
pub fn tang_to_units(tang: u64) -> Option<u64> {
    tang.checked_mul(UNITS_PER_TANG)
}

/// Convert smallest units into whole TANG.
/// Any fractional part is discarded.
pub fn units_to_tang(units: u64) -> u64 {
    units / UNITS_PER_TANG
}

/// Return the fractional part of a TANG amount.
pub fn fractional_units(units: u64) -> u64 {
    units % UNITS_PER_TANG
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_tang_equals_one_hundred_million_units() {
        assert_eq!(tang_to_units(1), Some(100_000_000));
    }

    #[test]
    fn ten_tang_conversion() {
        assert_eq!(tang_to_units(10), Some(1_000_000_000));
    }

    #[test]
    fn conversion_overflow_is_rejected() {
        assert_eq!(tang_to_units(u64::MAX), None);
    }

    #[test]
    fn whole_tang_conversion() {
        assert_eq!(units_to_tang(250_000_000), 2);
    }

    #[test]
    fn fractional_units_are_preserved() {
        assert_eq!(fractional_units(250_000_000), 50_000_000);
    }
}
