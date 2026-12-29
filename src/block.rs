
use crate::coinbase::CoinbaseTransaction;
use crate::config::BLOCK_VERSION;
use crate::transaction::UtxoTransaction;

/// Every transaction included in a block.
#[derive(Debug, Clone)]
pub enum BlockTransaction {
    Coinbase(CoinbaseTransaction),
    Transfer(UtxoTransaction),
}

/// Header containing the consensus information for a block.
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

/// A Tangible blockchain block.
#[derive(Debug, Clone)]
pub struct Block {
    pub header: BlockHeader,
    pub transactions: Vec<BlockTransaction>,
}

impl Block {
    pub fn new(
        height: u64,
        previous_hash: [u8; 32],
        transactions: Vec<BlockTransaction>,
        timestamp: u64,
        difficulty_target: [u8; 32],
    ) -> Self {
        Self {
            header: BlockHeader {
                version: BLOCK_VERSION,
                height,
                previous_hash,
                transaction_root: [0; 32],
                state_root: [0; 32],
                timestamp,
                difficulty_target,
                nonce: 0,
            },
            transactions,
        }
    }

    pub fn height(&self) -> u64 {
        self.header.height
    }

    pub fn transaction_count(&self) -> usize {
        self.transactions.len()
    }

    pub fn has_coinbase(&self) -> bool {
        matches!(
            self.transactions.first(),
            Some(BlockTransaction::Coinbase(_))
        )
    }
}
