
use crate::block::Transaction;
use crate::hash::sha256;

/// Hash a transaction using deterministic field encoding.
pub fn transaction_hash(tx: &Transaction) -> [u8; 32] {
    let mut data = Vec::new();

    data.extend_from_slice(b"TANGIBLE_TX_LEAF_V1");

    let sender = tx.sender.as_bytes();
    let recipient = tx.recipient.as_bytes();

    data.extend_from_slice(&(sender.len() as u32).to_le_bytes());
    data.extend_from_slice(sender);

    data.extend_from_slice(&(recipient.len() as u32).to_le_bytes());
    data.extend_from_slice(recipient);

    data.extend_from_slice(&tx.amount.to_le_bytes());
    data.extend_from_slice(&tx.fee.to_le_bytes());

    sha256(&data)
}

/// Calculate a Merkle root from transaction hashes.
pub fn merkle_root(transactions: &[Transaction]) -> [u8; 32] {
    if transactions.is_empty() {
        return sha256(b"TANGIBLE_EMPTY_MERKLE_V1");
    }

    let mut level: Vec<[u8; 32]> = transactions
        .iter()
        .map(transaction_hash)
        .collect();

    while level.len() > 1 {
        let mut next_level = Vec::new();

        for pair in level.chunks(2) {
            let left = pair[0];
            let right = if pair.len() == 2 {
                pair[1]
            } else {
                pair[0]
            };

            let mut data = Vec::with_capacity(65);
            data.push(1);
            data.extend_from_slice(&left);
            data.extend_from_slice(&right);

            next_level.push(sha256(&data));
        }

        level = next_level;
    }

    level[0]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_transaction() -> Transaction {
        Transaction {
            id: [0; 32],
            sender: "Alice".to_string(),
            recipient: "Bob".to_string(),
            amount: 100,
            fee: 1,
        }
    }

    #[test]
    fn empty_tree_has_root() {
        let root = merkle_root(&[]);
        assert_eq!(root.len(), 32);
    }

    #[test]
    fn transaction_root_is_deterministic() {
        let tx = sample_transaction();

        assert_eq!(
            merkle_root(&[tx.clone()]),
            merkle_root(&[tx])
        );
    }
}

/// Serialize a transaction deterministically.
pub fn serialize_transaction(tx: &Transaction) -> Vec<u8> {
    let mut data = Vec::new();

    data.extend_from_slice(b"TANGIBLE_TX_V1");

    data.extend_from_slice(&tx.id);

    let sender = tx.sender.as_bytes();
    data.extend_from_slice(&(sender.len() as u32).to_le_bytes());
    data.extend_from_slice(sender);

    let recipient = tx.recipient.as_bytes();
    data.extend_from_slice(&(recipient.len() as u32).to_le_bytes());
    data.extend_from_slice(recipient);

    data.extend_from_slice(&tx.amount.to_le_bytes());
    data.extend_from_slice(&tx.fee.to_le_bytes());

    data
}

/// Calculate a transaction ID from its serialized data.
pub fn transaction_id(tx: &Transaction) -> [u8; 32] {
    sha256(&serialize_transaction(tx))
}

