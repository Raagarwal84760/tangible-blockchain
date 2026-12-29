
use std::collections::HashMap;

use crate::transaction::UtxoTransaction;
use crate::TangibleError;

#[derive(Debug, Default)]
pub struct Mempool {
    transactions: HashMap<[u8; 32], UtxoTransaction>,
}

impl Mempool {
    pub fn new() -> Self {
        Self {
            transactions: HashMap::new(),
        }
    }

    pub fn add_transaction(
        &mut self,
        transaction: UtxoTransaction,
    ) -> Result<(), TangibleError> {
        if !transaction.verify_id() {
            return Err(TangibleError::InvalidTransaction(
                "Transaction ID is invalid".to_string(),
            ));
        }

        if transaction.inputs.is_empty() {
            return Err(TangibleError::InvalidTransaction(
                "Transaction has no inputs".to_string(),
            ));
        }

        if transaction.outputs.is_empty() {
            return Err(TangibleError::InvalidTransaction(
                "Transaction has no outputs".to_string(),
            ));
        }

        if self.transactions.contains_key(&transaction.id) {
            return Err(TangibleError::InvalidTransaction(
                "Transaction already exists in mempool".to_string(),
            ));
        }

        self.transactions.insert(transaction.id, transaction);
        Ok(())
    }

    pub fn remove_transaction(&mut self, id: &[u8; 32]) -> Option<UtxoTransaction> {
        self.transactions.remove(id)
    }

    pub fn get_transaction(&self, id: &[u8; 32]) -> Option<&UtxoTransaction> {
        self.transactions.get(id)
    }

    pub fn contains(&self, id: &[u8; 32]) -> bool {
        self.transactions.contains_key(id)
    }

    pub fn len(&self) -> usize {
        self.transactions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.transactions.is_empty()
    }

    pub fn clear(&mut self) {
        self.transactions.clear();
    }

    pub fn all_transactions(&self) -> Vec<&UtxoTransaction> {
        self.transactions.values().collect()
    }
}
