
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TangibleError {
    InvalidData(String),
    InvalidTransaction(String),
    InvalidBlock(String),
    Consensus(String),
    Storage(String),
    Network(String),
}

impl fmt::Display for TangibleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidData(message) =>
                write!(f, "Invalid data: {}", message),
            Self::InvalidTransaction(message) =>
                write!(f, "Invalid transaction: {}", message),
            Self::InvalidBlock(message) =>
                write!(f, "Invalid block: {}", message),
            Self::Consensus(message) =>
                write!(f, "Consensus error: {}", message),
            Self::Storage(message) =>
                write!(f, "Storage error: {}", message),
            Self::Network(message) =>
                write!(f, "Network error: {}", message),
        }
    }
}

impl Error for TangibleError {}

pub type Result<T> = std::result::Result<T, TangibleError>;
