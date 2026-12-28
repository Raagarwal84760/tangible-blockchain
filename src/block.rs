
use crate::utxo::{TxOutput, UtxoTransaction};

#[derive(Debug, Clone)]
pub struct BlockHeader {
    pub version: u32,
    pub height: u64,
    pub previous_hash: [u8; 32],
    pub transaction_root: [u8; 32],
    pub state_root: [u8; 32],
    pub timestamp: u64,
    pub difficulty_target: [u8; 32],
    pub nonce: u64,
}

#[derive(Debug, Clone)]
pub enum Transaction {
    Coinbase {
        id: [u8; 32],
        outputs: Vec<TxOutput>,
    },
    Transfer(UtxoTransaction),
}

#[derive(Debug, Clone)]
pub struct Block {
    pub header: BlockHeader,
    pub transactions: Vec<Transaction>,
}

impl Block {
    pub fn new(
        height: u64,
        previous_hash: [u8; 32],
        transactions: Vec<Transaction>,
        timestamp: u64,
    ) -> Self {
        Self {
            header: BlockHeader {
                version: 1,
                height,
                previous_hash,
                transaction_root: [0; 32],
                state_root: [0; 32],
                timestamp,
                difficulty_target: [0xff; 32],
                nonce: 0,
            },
            transactions,
        }
    }
}
