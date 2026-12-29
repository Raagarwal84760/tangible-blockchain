

use crate::amount::UNITS_PER_TANG;
use crate::config::MAX_SUPPLY;
use crate::hash::sha256;
use crate::reward::block_subsidy;
use crate::transaction::TxOutput;

/// A special transaction that creates mining rewards.
#[derive(Debug, Clone)]
pub struct CoinbaseTransaction {
    pub id: [u8; 32],
    pub height: u64,
    pub outputs: Vec<TxOutput>,
}

impl CoinbaseTransaction {
    pub fn new(
        height: u64,
        outputs: Vec<TxOutput>,
    ) -> Result<Self, &'static str> {
        if outputs.is_empty() {
            return Err("Coinbase must have at least one output");
        }

        for output in &outputs {
            if output.amount == 0 {
                return Err("Coinbase output cannot be zero");
            }
        }

        let mut transaction = Self {
            id: [0; 32],
            height,
            outputs,
        };

        transaction.id = transaction.calculate_id();

        Ok(transaction)
    }

    /// Serialize the coinbase transaction without its ID.
    pub fn unsigned_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();

        bytes.extend_from_slice(b"TANGIBLE_COINBASE_V1");
        bytes.extend_from_slice(&self.height.to_le_bytes());

        bytes.extend_from_slice(
            &(self.outputs.len() as u32).to_le_bytes()
        );

        for output in &self.outputs {
            bytes.extend_from_slice(&output.amount.to_le_bytes());
            bytes.extend_from_slice(&output.public_key_hash);
        }

        bytes
    }

    pub fn calculate_id(&self) -> [u8; 32] {
        sha256(&self.unsigned_bytes())
    }

    pub fn verify_id(&self) -> bool {
        self.id == self.calculate_id()
    }
}

/// Calculate the maximum permitted coinbase amount.
/// All monetary values are expressed in the smallest TANG unit.
pub fn maximum_coinbase_amount(
    height: u64,
    transaction_fees: u64,
) -> Option<u64> {
    let subsidy = block_subsidy(height)
        .checked_mul(UNITS_PER_TANG)?;

    subsidy.checked_add(transaction_fees)
}

/// Check that the miner does not claim more than permitted.
pub fn validate_coinbase_reward(
    coinbase: &CoinbaseTransaction,
    transaction_fees: u64,
) -> Result<(), &'static str> {
    if !coinbase.verify_id() {
        return Err("Invalid coinbase transaction ID");
    }

    let maximum = maximum_coinbase_amount(
        coinbase.height,
        transaction_fees,
    )
    .ok_or("Coinbase reward calculation overflow")?;

    let mut total = 0u64;

    for output in &coinbase.outputs {
        total = total
            .checked_add(output.amount)
            .ok_or("Coinbase amount overflow")?;
    }

    if total > maximum {
        return Err("Coinbase reward exceeds permitted amount");
    }

    if total > MAX_SUPPLY.saturating_mul(UNITS_PER_TANG) {
        return Err("Coinbase exceeds maximum supply");
    }

    Ok(())
}
