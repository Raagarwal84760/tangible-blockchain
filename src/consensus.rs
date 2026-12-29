
use crate::config::{
    BLOCK_VERSION,
    MAX_BLOCK_SIZE,
};
use crate::block::Block;
use crate::hash::hash_block_header;
use crate::pow::verify_pow;
use crate::TangibleError;

pub fn validate_block_structure(block: &Block) -> Result<(), TangibleError> {
    if block.header.version != BLOCK_VERSION {
        return Err(TangibleError::InvalidBlock(
            "Unsupported block version".to_string(),
        ));
    }

    if block.transactions.is_empty() {
        return Err(TangibleError::InvalidBlock(
            "Block has no transactions".to_string(),
        ));
    }

    if !block.has_coinbase() {
        return Err(TangibleError::InvalidBlock(
            "Block must begin with a coinbase transaction".to_string(),
        ));
    }

    let serialized_header = hash_block_header(&block.header);

    if serialized_header.is_empty() {
        return Err(TangibleError::InvalidBlock(
            "Invalid block header".to_string(),
        ));
    }

    if block.transactions.len() > MAX_BLOCK_SIZE {
        return Err(TangibleError::InvalidBlock(
            "Too many transactions in block".to_string(),
        ));
    }

    Ok(())
}

pub fn validate_block_pow(block: &Block) -> Result<(), TangibleError> {
    let header_data = hash_block_header(&block.header);

    if !verify_pow(
        &header_data,
        block.header.nonce,
        &block.header.difficulty_target,
    ) {
        return Err(TangibleError::Consensus(
            "Block proof of work is invalid".to_string(),
        ));
    }

    Ok(())
}
