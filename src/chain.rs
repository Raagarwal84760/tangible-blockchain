
use crate::block::Block;
use crate::hash::hash_block_header;
use crate::merkle::merkle_root;

pub struct Chain {
    blocks: Vec<Block>,
}

impl Chain {
    pub fn new(genesis: Block) -> Result<Self, &'static str> {
        if genesis.header.height != 0 {
            return Err("Genesis block must have height 0");
        }

        if genesis.header.previous_hash != [0; 32] {
            return Err("Genesis block must have a zero previous hash");
        }

        let calculated_root = merkle_root(&genesis.transactions);

        if genesis.header.transaction_root != calculated_root {
            return Err("Invalid genesis transaction root");
        }

        Ok(Self {
            blocks: vec![genesis],
        })
    }

    pub fn height(&self) -> u64 {
        self.blocks.last().unwrap().header.height
    }

    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }

    pub fn latest_hash(&self) -> [u8; 32] {
        hash_block_header(&self.blocks.last().unwrap().header)
    }

    pub fn latest_transaction_root(&self) -> [u8; 32] {
        self.blocks.last().unwrap().header.transaction_root
    }

    pub fn validate_block(&self, block: &Block) -> Result<(), &'static str> {
        let expected_height = self.height() + 1;

        if block.header.height != expected_height {
            return Err("Invalid block height");
        }

        if block.header.previous_hash != self.latest_hash() {
            return Err("Previous block hash does not match");
        }

        let calculated_root = merkle_root(&block.transactions);

        if block.header.transaction_root != calculated_root {
            return Err("Invalid transaction Merkle root");
        }

        Ok(())
    }

    pub fn add_block(&mut self, block: Block) -> Result<(), &'static str> {
        self.validate_block(&block)?;
        self.blocks.push(block);
        Ok(())
    }
}
