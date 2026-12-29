
use crate::block::BlockTransaction;
use crate::hash::sha256;
use crate::transaction::UtxoTransaction;

/// Return the canonical unsigned serialization of a transfer.
pub fn serialize_transaction(tx: &UtxoTransaction) -> Vec<u8> {
    tx.unsigned_bytes()
}

/// Calculate a transfer transaction ID.
pub fn transaction_id(tx: &UtxoTransaction) -> [u8; 32] {
    tx.calculate_id()
}

/// Calculate the ID of either type of block transaction.
pub fn block_transaction_id(tx: &BlockTransaction) -> [u8; 32] {
    match tx {
        BlockTransaction::Coinbase(coinbase) => coinbase.id,
        BlockTransaction::Transfer(transfer) => transfer.id,
    }
}

/// Calculate a domain-separated Merkle leaf.
fn merkle_leaf(
    transaction: &BlockTransaction,
) -> [u8; 32] {
    let mut data = Vec::new();

    match transaction {
        BlockTransaction::Coinbase(coinbase) => {
            data.push(0);
            data.extend_from_slice(&coinbase.id);
        }
        BlockTransaction::Transfer(transfer) => {
            data.push(1);
            data.extend_from_slice(&transfer.id);
        }
    }

    let mut prefixed = b"TANGIBLE_MERKLE_LEAF_V1".to_vec();
    prefixed.extend_from_slice(&data);

    sha256(&prefixed)
}

/// Calculate a Merkle parent from two child hashes.
fn merkle_parent(
    left: &[u8; 32],
    right: &[u8; 32],
) -> [u8; 32] {
    let mut data = b"TANGIBLE_MERKLE_NODE_V1".to_vec();

    data.extend_from_slice(left);
    data.extend_from_slice(right);

    sha256(&data)
}

/// Calculate the Merkle root of block transactions.
pub fn merkle_root(
    transactions: &[BlockTransaction],
) -> [u8; 32] {
    if transactions.is_empty() {
        return sha256(b"TANGIBLE_EMPTY_MERKLE_V1");
    }

    let mut level: Vec<[u8; 32]> = transactions
        .iter()
        .map(merkle_leaf)
        .collect();

    while level.len() > 1 {
        let mut next_level = Vec::new();

        for pair in level.chunks(2) {
            let left = &pair[0];

            let right = if pair.len() == 2 {
                &pair[1]
            } else {
                left
            };

            next_level.push(merkle_parent(left, right));
        }

        level = next_level;
    }

    level[0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_tree_has_deterministic_root() {
        let first = merkle_root(&[]);
        let second = merkle_root(&[]);

        assert_eq!(first, second);
    }

    #[test]
    fn merkle_parent_is_deterministic() {
        let left = [1u8; 32];
        let right = [2u8; 32];

        assert_eq!(
            merkle_parent(&left, &right),
            merkle_parent(&left, &right)
        );
    }

    #[test]
    fn merkle_parent_changes_with_input() {
        let left = [1u8; 32];
        let right = [2u8; 32];
        let different = [3u8; 32];

        assert_ne!(
            merkle_parent(&left, &right),
            merkle_parent(&left, &different)
        );
    }
}
