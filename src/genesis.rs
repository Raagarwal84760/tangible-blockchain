
use crate::block::Block;
use crate::merkle::merkle_root;

/// Create the initial Tangible development genesis block.
///
/// This version has no premine or initial coin allocation.
pub fn create_genesis_block(
    timestamp: u64,
) -> Block {
    let mut genesis = Block::new(
        0,
        [0; 32],
        Vec::new(),
        timestamp,
        [0xff; 32],
    );

    genesis.header.transaction_root =
        merkle_root(&genesis.transactions);

    genesis
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_genesis_block() {
        let genesis = create_genesis_block(1);

        assert_eq!(genesis.header.height, 0);
        assert_eq!(genesis.header.previous_hash, [0; 32]);
        assert!(genesis.transactions.is_empty());
        assert_eq!(
            genesis.header.transaction_root,
            merkle_root(&genesis.transactions)
        );
    }
}
