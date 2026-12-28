
use std::collections::HashMap;

/// Identifies a specific transaction output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OutPoint {
    pub transaction_id: [u8; 32],
    pub output_index: u32,
}

/// An input spends a previously created output.
#[derive(Debug, Clone)]
pub struct TxInput {
    pub previous_output: OutPoint,
    pub public_key: Vec<u8>,
    pub signature: Vec<u8>,
}

/// An output creates spendable value.
#[derive(Debug, Clone)]
pub struct TxOutput {
    pub amount: u64,
    pub public_key_hash: [u8; 20],
}

/// A Bitcoin-style transaction.
#[derive(Debug, Clone)]
pub struct UtxoTransaction {
    pub id: [u8; 32],
    pub inputs: Vec<TxInput>,
    pub outputs: Vec<TxOutput>,
}

/// Stores all currently unspent transaction outputs.
pub struct UtxoSet {
    outputs: HashMap<OutPoint, TxOutput>,
}

impl UtxoSet {
    /// Create an empty UTXO set.
    pub fn new() -> Self {
        Self {
            outputs: HashMap::new(),
        }
    }

    /// Add an unspent output.
    pub fn insert(
        &mut self,
        outpoint: OutPoint,
        output: TxOutput,
    ) -> Result<(), &'static str> {
        if output.amount == 0 {
            return Err("Output amount must be greater than zero");
        }

        if self.outputs.contains_key(&outpoint) {
            return Err("Output already exists");
        }

        self.outputs.insert(outpoint, output);
        Ok(())
    }

    /// Find an unspent output.
    pub fn get(&self, outpoint: &OutPoint) -> Option<&TxOutput> {
        self.outputs.get(outpoint)
    }

    /// Remove a spent output.
    pub fn remove(
        &mut self,
        outpoint: &OutPoint,
    ) -> Option<TxOutput> {
        self.outputs.remove(outpoint)
    }

    /// Return the number of unspent outputs.
    pub fn len(&self) -> usize {
        self.outputs.len()
    }

    /// Check whether the UTXO set is empty.
    pub fn is_empty(&self) -> bool {
        self.outputs.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_outpoint() -> OutPoint {
        OutPoint {
            transaction_id: [1; 32],
            output_index: 0,
        }
    }

    fn sample_output() -> TxOutput {
        TxOutput {
            amount: 100,
            public_key_hash: [2; 20],
        }
    }

    #[test]
    fn creates_empty_utxo_set() {
        let set = UtxoSet::new();

        assert!(set.is_empty());
        assert_eq!(set.len(), 0);
    }

    #[test]
    fn inserts_and_finds_output() {
        let mut set = UtxoSet::new();
        let outpoint = sample_outpoint();

        assert!(set.insert(outpoint, sample_output()).is_ok());
        assert_eq!(set.len(), 1);
        assert_eq!(set.get(&outpoint).unwrap().amount, 100);
    }

    #[test]
    fn removes_spent_output() {
        let mut set = UtxoSet::new();
        let outpoint = sample_outpoint();

        set.insert(outpoint, sample_output()).unwrap();

        let removed = set.remove(&outpoint);

        assert!(removed.is_some());
        assert!(set.is_empty());
    }

    #[test]
    fn rejects_duplicate_output() {
        let mut set = UtxoSet::new();
        let outpoint = sample_outpoint();

        set.insert(outpoint, sample_output()).unwrap();

        assert!(set.insert(outpoint, sample_output()).is_err());
    }

    #[test]
    fn rejects_zero_value_output() {
        let mut set = UtxoSet::new();

        let output = TxOutput {
            amount: 0,
            public_key_hash: [2; 20],
        };

        assert!(set.insert(sample_outpoint(), output).is_err());
    }
}
