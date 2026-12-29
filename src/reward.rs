
use crate::amount::UNITS_PER_TANG;
use crate::config::{
    HALVING_INTERVAL,
    INITIAL_BLOCK_REWARD,
};

/// Calculate the mining subsidy in smallest TANG units.
pub fn block_subsidy(height: u64) -> u64 {
    let halvings = height / HALVING_INTERVAL;

    if halvings >= 64 {
        return 0;
    }

    INITIAL_BLOCK_REWARD
        .saturating_mul(UNITS_PER_TANG)
        >> halvings
}

/// Calculate miner reward, including transaction fees.
pub fn miner_reward(
    height: u64,
    transaction_fees: u64,
) -> Option<u64> {
    block_subsidy(height).checked_add(transaction_fees)
}

/// Calculate the theoretical mining supply in smallest units.
pub fn theoretical_max_supply() -> Option<u64> {
    let mut total = 0u64;
    let mut reward = block_subsidy(0);

    while reward > 0 {
        let period_reward =
            reward.checked_mul(HALVING_INTERVAL)?;

        total = total.checked_add(period_reward)?;

        reward >>= 1;
    }

    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_reward_is_ten_tang() {
        assert_eq!(
            block_subsidy(0),
            1_000_000_000
        );
    }

    #[test]
    fn reward_halves() {
        assert_eq!(
            block_subsidy(210_000),
            500_000_000
        );

        assert_eq!(
            block_subsidy(420_000),
            250_000_000
        );
    }

    #[test]
    fn fees_are_added() {
        assert_eq!(
            miner_reward(0, 100),
            Some(1_000_000_100)
        );
    }

    #[test]
    fn supply_matches_reward_schedule() {
        assert_eq!(
            theoretical_max_supply(),
            Some(3_937_500_000_000_000)
        );
    }
}
