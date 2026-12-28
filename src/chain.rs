
use crate::block::Block;
use crate::hash::hash_block_header;

pub struct Chain {
    blocks: Vec<Block>,
}

impl Chain {
    /// Create a chain with its genesis block.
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

    /// Return the current blockchain height.
    pub fn height(&self) -> u64 {
        self.blocks.last().unwrap().header.height
    }

    /// Return the latest block hash.
    pub fn latest_hash(&self) -> [u8; 32] {
        hash_block_header(&self.blocks.last().unwrap().header)
    }

    /// Add a block if its height and previous hash match.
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

    /// Return the number of blocks stored.
    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }
}
