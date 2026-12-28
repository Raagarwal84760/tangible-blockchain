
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
#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::Transaction;

    fn create_genesis() -> Block {
        let transactions = vec![
            Transaction {
                id: [0; 32],
                sender: "Alice".to_string(),
                recipient: "Bob".to_string(),
                amount: 100,
                fee: 1,
            },
        ];

        let mut genesis = Block::new(
            0,
            [0; 32],
            transactions,
            1,
        );

        genesis.header.transaction_root =
            merkle_root(&genesis.transactions);

        genesis
    }

    fn create_next_block(chain: &Chain) -> Block {
        let transactions = vec![
            Transaction {
                id: [0; 32],
                sender: "Charlie".to_string(),
                recipient: "David".to_string(),
                amount: 50,
                fee: 1,
            },
        ];

        let mut block = Block::new(
            chain.height() + 1,
            chain.latest_hash(),
            transactions,
            2,
        );

        block.header.transaction_root =
            merkle_root(&block.transactions);

        block
    }

    #[test]
    fn accepts_valid_block() {
        let genesis = create_genesis();
        let mut chain = Chain::new(genesis).unwrap();

        let block = create_next_block(&chain);

        assert!(chain.add_block(block).is_ok());
        assert_eq!(chain.height(), 1);
        assert_eq!(chain.block_count(), 2);
    }

    #[test]
    fn rejects_wrong_block_height() {
        let genesis = create_genesis();
        let chain = Chain::new(genesis).unwrap();

        let mut block = create_next_block(&chain);
        block.header.height = 5;

        assert!(chain.validate_block(&block).is_err());
    }

    #[test]
    fn rejects_wrong_previous_hash() {
        let genesis = create_genesis();
        let chain = Chain::new(genesis).unwrap();

        let mut block = create_next_block(&chain);
        block.header.previous_hash = [9; 32];

        assert!(chain.validate_block(&block).is_err());
    }

    #[test]
    fn rejects_wrong_merkle_root() {
        let genesis = create_genesis();
        let chain = Chain::new(genesis).unwrap();

        let mut block = create_next_block(&chain);
        block.header.transaction_root = [9; 32];

        assert!(chain.validate_block(&block).is_err());
    }
}
