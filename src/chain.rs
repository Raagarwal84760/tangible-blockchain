
use crate::block::Block;
use crate::hash::hash_block_header;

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

    pub fn add_block(&mut self, block: Block) -> Result<(), &'static str> {
        let expected_height = self.height() + 1;
        let expected_previous_hash = self.latest_hash();

        if block.header.height != expected_height {
            return Err("Invalid block height");
        }

        if block.header.previous_hash != expected_previous_hash {
            return Err("Previous block hash does not match");
        }

        self.blocks.push(block);

        Ok(())
    }
}
