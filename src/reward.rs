
use crate::config::{
    HALVING_INTERVAL,
    INITIAL_BLOCK_REWARD,
};

/// Calculate the mining subsidy at a given block height.
pub fn block_subsidy(height: u64) -> u64 {
    let halvings = height / HALVING_INTERVAL;

    if halvings >= 64 {
        return 0;
    }

    INITIAL_BLOCK_REWARD >> halvings
}

/// Calculate the miner reward, including transaction fees.
pub fn miner_reward(
    height: u64,
    transaction_fees: u64,
) -> Option<u64> {
    block_subsidy(height).checked_add(transaction_fees)
}

/// Calculate the theoretical supply under whole-unit rewards.
pub fn theoretical_max_supply() -> Option<u64> {
    let mut total = 0u64;
    let mut reward = INITIAL_BLOCK_REWARD;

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
    fn initial_reward_is_ten() {
        assert_eq!(block_subsidy(0), 10);
    }

    #[test]
    fn reward_halves() {
        assert_eq!(block_subsidy(210_000), 5);
        assert_eq!(block_subsidy(420_000), 2);
    }

    #[test]
    fn reward_eventually_becomes_zero() {
        assert_eq!(block_subsidy(64 * 210_000), 0);
    }

    #[test]
    fn fees_are_added() {
        assert_eq!(miner_reward(0, 2), Some(12));
    }

    #[test]
    fn supply_matches_reward_schedule() {
        assert_eq!(
            theoretical_max_supply(),
            Some(3_780_000)
        );
    }
}
