
use crate::hash::sha256;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OutPoint {
    pub transaction_id: [u8; 32],
    pub output_index: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxInput {
    pub previous_output: OutPoint,
    pub public_key: Vec<u8>,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxOutput {
    pub amount: u64,
    pub public_key_hash: [u8; 20],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UtxoTransaction {
    pub id: [u8; 32],
    pub inputs: Vec<TxInput>,
    pub outputs: Vec<TxOutput>,
}

impl UtxoTransaction {
    pub fn new(
        inputs: Vec<TxInput>,
        outputs: Vec<TxOutput>,
    ) -> Self {
        let mut tx = Self {
            id: [0; 32],
            inputs,
            outputs,
        };

        tx.id = tx.calculate_id();
        tx
    }

    pub fn unsigned_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();

        bytes.extend_from_slice(b"TANGIBLE_UTXO_TX_V1");

        bytes.extend_from_slice(
            &(self.inputs.len() as u64).to_le_bytes()
        );

        for input in &self.inputs {
            bytes.extend_from_slice(
                &input.previous_output.transaction_id
            );

            bytes.extend_from_slice(
                &input.previous_output.output_index.to_le_bytes()
            );

            bytes.extend_from_slice(
                &(input.public_key.len() as u64).to_le_bytes()
            );

            bytes.extend_from_slice(&input.public_key);
        }

        bytes.extend_from_slice(
            &(self.outputs.len() as u64).to_le_bytes()
        );

        for output in &self.outputs {
            bytes.extend_from_slice(
                &output.amount.to_le_bytes()
            );

            bytes.extend_from_slice(
                &output.public_key_hash
            );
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
