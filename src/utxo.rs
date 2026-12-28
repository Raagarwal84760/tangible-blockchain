
use std::collections::{HashMap, HashSet};

use k256::ecdsa::signature::Signer;
use k256::ecdsa::{Signature, SigningKey};
use ripemd::Ripemd160;
use sha2::{Digest, Sha256};

use crate::signature::verify_signature;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OutPoint {
    pub transaction_id: [u8; 32],
    pub output_index: u32,
}

#[derive(Debug, Clone)]
pub struct TxInput {
    pub previous_output: OutPoint,
    pub public_key: Vec<u8>,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct TxOutput {
    pub amount: u64,
    pub public_key_hash: [u8; 20],
}

#[derive(Debug, Clone)]
pub struct UtxoTransaction {
    pub id: [u8; 32],
    pub inputs: Vec<TxInput>,
    pub outputs: Vec<TxOutput>,
}
#[derive(Debug, Clone)]
pub struct UtxoSet {
    outputs: HashMap<OutPoint, TxOutput>,
}

/// Calculate RIPEMD160(SHA256(public key)).
pub fn public_key_hash(public_key: &[u8]) -> [u8; 20] {
    let sha_hash = Sha256::digest(public_key);
    let ripe_hash = Ripemd160::digest(sha_hash);

    let mut result = [0u8; 20];
    result.copy_from_slice(&ripe_hash);
    result
}

/// Serialize transaction data without signatures.
pub fn serialize_unsigned_transaction(
    tx: &UtxoTransaction,
) -> Vec<u8> {
    let mut data = Vec::new();

    data.extend_from_slice(b"TANGIBLE_UTXO_TX_V1");
    data.extend_from_slice(&(tx.inputs.len() as u32).to_le_bytes());

    for input in &tx.inputs {
        data.extend_from_slice(
            &input.previous_output.transaction_id
        );

        data.extend_from_slice(
            &input.previous_output.output_index.to_le_bytes()
        );

        data.extend_from_slice(
            &(input.public_key.len() as u32).to_le_bytes()
        );

        data.extend_from_slice(&input.public_key);
    }

    data.extend_from_slice(&(tx.outputs.len() as u32).to_le_bytes());

    for output in &tx.outputs {
        data.extend_from_slice(&output.amount.to_le_bytes());
        data.extend_from_slice(&output.public_key_hash);
    }

    data
}

/// Calculate the transaction ID.
pub fn calculate_transaction_id(
    tx: &UtxoTransaction,
) -> [u8; 32] {
    let hash = Sha256::digest(
        serialize_unsigned_transaction(tx)
    );

    let mut result = [0u8; 32];
    result.copy_from_slice(&hash);
    result
}

impl UtxoSet {
    pub fn apply_transactions(
    &mut self,
    transactions: &[UtxoTransaction],
) -> Result<u64, &'static str> {
    // Work on a temporary copy first.
    let mut working_set = self.clone();

    let mut total_fees = 0u64;

    for tx in transactions {
        let fee = working_set.apply_transaction(tx)?;

        total_fees = total_fees
            .checked_add(fee)
            .ok_or("Fee total overflow")?;
    }

    // Save changes only after every transaction succeeds.
    self.outputs = working_set.outputs;

    Ok(total_fees)
    }
    pub fn new() -> Self {
        Self {
            outputs: HashMap::new(),
        }
    }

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

    pub fn get(&self, outpoint: &OutPoint) -> Option<&TxOutput> {
        self.outputs.get(outpoint)
    }

    pub fn remove(
        &mut self,
        outpoint: &OutPoint,
    ) -> Option<TxOutput> {
        self.outputs.remove(outpoint)
    }

    pub fn len(&self) -> usize {
        self.outputs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.outputs.is_empty()
    }

    /// Validate and apply a UTXO transaction.
    pub fn apply_transaction(
        &mut self,
        tx: &UtxoTransaction,
    ) -> Result<u64, &'static str> {
        if tx.inputs.is_empty() {
            return Err("Transaction must have inputs");
        }

        if tx.outputs.is_empty() {
            return Err("Transaction must have outputs");
        }

        if tx.id != calculate_transaction_id(tx) {
            return Err("Invalid transaction ID");
        }

        let message = serialize_unsigned_transaction(tx);
        let mut seen_inputs = HashSet::new();
        let mut input_total = 0u64;

        // Validate every input before modifying the UTXO set.
        for input in &tx.inputs {
            if !seen_inputs.insert(input.previous_output) {
                return Err("Duplicate transaction input");
            }

            let previous_output = self.outputs
                .get(&input.previous_output)
                .ok_or("Referenced output does not exist or is spent")?;

            if public_key_hash(&input.public_key)
                != previous_output.public_key_hash
            {
                return Err("Public key does not own this output");
            }

            if !verify_signature(
                &input.public_key,
                &message,
                &input.signature,
            ) {
                return Err("Invalid input signature");
            }

            input_total = input_total
                .checked_add(previous_output.amount)
                .ok_or("Input value overflow")?;
        }

        let mut output_total = 0u64;

        for output in &tx.outputs {
            if output.amount == 0 {
                return Err("Output amount must be greater than zero");
            }

            output_total = output_total
                .checked_add(output.amount)
                .ok_or("Output value overflow")?;
        }

        if output_total > input_total {
            return Err("Insufficient input value");
        }

        // Check output identifiers before modifying the set.
        for (index, _) in tx.outputs.iter().enumerate() {
            let output_index =
                u32::try_from(index).map_err(|_| "Too many outputs")?;

            let outpoint = OutPoint {
                transaction_id: tx.id,
                output_index,
            };

            if self.outputs.contains_key(&outpoint) {
                return Err("Transaction output already exists");
            }
        }

        let fee = input_total - output_total;

        // Spend the inputs.
        for input in &tx.inputs {
            self.outputs.remove(&input.previous_output);
        }

        // Create the new outputs.
        for (index, output) in tx.outputs.iter().enumerate() {
            let output_index =
                u32::try_from(index).expect("Output count was checked");

            let outpoint = OutPoint {
                transaction_id: tx.id,
                output_index,
            };

            self.outputs.insert(outpoint, output.clone());
        }

        Ok(fee)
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

        assert!(set.remove(&outpoint).is_some());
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

    #[test]
    fn spends_output_and_creates_change() {
        let signing_key =
            SigningKey::from_bytes((&[7u8; 32]).into()).unwrap();

        let public_key = signing_key
            .verifying_key()
            .to_encoded_point(false)
            .as_bytes()
            .to_vec();

        let mut set = UtxoSet::new();
        let previous = sample_outpoint();

        set.insert(
            previous,
            TxOutput {
                amount: 100,
                public_key_hash: public_key_hash(&public_key),
            },
        ).unwrap();

        let mut tx = UtxoTransaction {
            id: [0; 32],
            inputs: vec![
                TxInput {
                    previous_output: previous,
                    public_key: public_key.clone(),
                    signature: Vec::new(),
                },
            ],
            outputs: vec![
                TxOutput {
                    amount: 90,
                    public_key_hash: [3; 20],
                },
            ],
        };

        tx.id = calculate_transaction_id(&tx);

        let message = serialize_unsigned_transaction(&tx);
        let signature: Signature = signing_key.sign(&message);

        tx.inputs[0].signature = signature.to_bytes().to_vec();

        let fee = set.apply_transaction(&tx).unwrap();

        assert_eq!(fee, 10);
        assert!(set.get(&previous).is_none());

        let new_output = OutPoint {
            transaction_id: tx.id,
            output_index: 0,
        };

        assert_eq!(set.get(&new_output).unwrap().amount, 90);
    }

    #[test]
    fn rejects_double_spending() {
        let mut set = UtxoSet::new();
        let previous = sample_outpoint();

        set.insert(previous, sample_output()).unwrap();

        assert!(set.remove(&previous).is_some());
        assert!(set.get(&previous).is_none());
    }

    #[test]
    fn rejects_insufficient_input_value() {
        let signing_key =
            SigningKey::from_bytes((&[7u8; 32]).into()).unwrap();

        let public_key = signing_key
            .verifying_key()
            .to_encoded_point(false)
            .as_bytes()
            .to_vec();

        let previous = sample_outpoint();
        let mut set = UtxoSet::new();

        set.insert(
            previous,
            TxOutput {
                amount: 100,
                public_key_hash: public_key_hash(&public_key),
            },
        ).unwrap();

        let mut tx = UtxoTransaction {
            id: [0; 32],
            inputs: vec![
                TxInput {
                    previous_output: previous,
                    public_key: public_key.clone(),
                    signature: Vec::new(),
                },
            ],
            outputs: vec![
                TxOutput {
                    amount: 110,
                    public_key_hash: [3; 20],
                },
            ],
        };

        tx.id = calculate_transaction_id(&tx);

        let message = serialize_unsigned_transaction(&tx);
        let signature: Signature = signing_key.sign(&message);

        tx.inputs[0].signature = signature.to_bytes().to_vec();

        assert_eq!(
            set.apply_transaction(&tx),
            Err("Insufficient input value")
        );

        assert!(set.get(&previous).is_some());
    }

    #[test]
    fn rejects_invalid_signature() {
        let signing_key =
            SigningKey::from_bytes((&[7u8; 32]).into()).unwrap();

        let public_key = signing_key
            .verifying_key()
            .to_encoded_point(false)
            .as_bytes()
            .to_vec();

        let previous = sample_outpoint();
        let mut set = UtxoSet::new();

        set.insert(
            previous,
            TxOutput {
                amount: 100,
                public_key_hash: public_key_hash(&public_key),
            },
        ).unwrap();

        let mut tx = UtxoTransaction {
            id: [0; 32],
            inputs: vec![
                TxInput {
                    previous_output: previous,
                    public_key: public_key.clone(),
                    signature: vec![0; 64],
                },
            ],
            outputs: vec![
                TxOutput {
                    amount: 90,
                    public_key_hash: [3; 20],
                },
            ],
        };

        tx.id = calculate_transaction_id(&tx);

        assert_eq!(
            set.apply_transaction(&tx),
            Err("Invalid input signature")
        );

        assert!(set.get(&previous).is_some());
    }

    #[test]
    fn rejects_duplicate_inputs() {
        let signing_key =
            SigningKey::from_bytes((&[7u8; 32]).into()).unwrap();

        let public_key = signing_key
            .verifying_key()
            .to_encoded_point(false)
            .as_bytes()
            .to_vec();

        let previous = sample_outpoint();
        let mut set = UtxoSet::new();

        set.insert(
            previous,
            TxOutput {
                amount: 100,
                public_key_hash: public_key_hash(&public_key),
            },
        ).unwrap();

        let mut tx = UtxoTransaction {
            id: [0; 32],
            inputs: vec![
                TxInput {
                    previous_output: previous,
                    public_key: public_key.clone(),
                    signature: Vec::new(),
                },
                TxInput {
                    previous_output: previous,
                    public_key: public_key.clone(),
                    signature: Vec::new(),
                },
            ],
            outputs: vec![
                TxOutput {
                    amount: 90,
                    public_key_hash: [3; 20],
                },
            ],
        };

        tx.id = calculate_transaction_id(&tx);

        let message = serialize_unsigned_transaction(&tx);
        let signature: Signature = signing_key.sign(&message);

        for input in &mut tx.inputs {
            input.signature = signature.to_bytes().to_vec();
        }

        assert_eq!(
            set.apply_transaction(&tx),
            Err("Duplicate transaction input")
        );

        assert_eq!(set.len(), 1);
    }
    
    #[test]
    fn batch_failure_does_not_change_utxo_set() {
        let mut set = UtxoSet::new();
        let previous = sample_outpoint();

        set.insert(previous, sample_output()).unwrap();

        let invalid_tx = UtxoTransaction {
            id: [0; 32],
            inputs: vec![],
            outputs: vec![],
        };

        let result = set.apply_transactions(&[invalid_tx]);

        assert_eq!(
            result,
            Err("Transaction must have inputs")
        );

        assert_eq!(set.len(), 1);
        assert!(set.get(&previous).is_some());
    }

}
