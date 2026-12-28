
use crate::block::Transaction;
use crate::merkle::transaction_id;
use crate::signature::verify_signature;

/// Validate a transaction before it is accepted.
pub fn validate_transaction(
    tx: &Transaction,
    public_key: &[u8],
    signature: &[u8],
) -> Result<(), &'static str> {

    // Check sender.
    if tx.sender.trim().is_empty() {
        return Err("Sender cannot be empty");
    }

    // Check recipient.
    if tx.recipient.trim().is_empty() {
        return Err("Recipient cannot be empty");
    }

    // Check transaction amount.
    if tx.amount == 0 {
        return Err("Transaction amount must be greater than zero");
    }

    // Check transaction ID.
    if tx.id != transaction_id(tx) {
        return Err("Invalid transaction ID");
    }

    // Check transaction signature.
    if !verify_signature(
        public_key,
        &crate::merkle::serialize_transaction(tx),
        signature,
    ) {
        return Err("Invalid transaction signature");
    }

    Ok(())
}
