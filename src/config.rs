
pub const COIN_NAME: &str = "Tangible";
pub const COIN_TICKER: &str = "TANG";

// Monetary rules
pub const MAX_SUPPLY: u64 = 4_200_000;
pub const INITIAL_BLOCK_REWARD: u64 = 10;
pub const HALVING_INTERVAL: u64 = 210_000;

// Blockchain rules
pub const TARGET_BLOCK_TIME: u64 = 600;
pub const DIFFICULTY_ADJUSTMENT_INTERVAL: u64 = 2_016;
pub const COINBASE_MATURITY: u64 = 100;

// Consensus
pub const BLOCK_VERSION: u32 = 1;
pub const MAX_BLOCK_SIZE: usize = 1_000_000;
pub const MAX_TRANSACTION_SIZE: usize = 100_000;

// Network
pub const MAINNET_MAGIC: [u8; 4] = [0x54, 0x41, 0x4E, 0x47];
pub const TESTNET_MAGIC: [u8; 4] = [0x54, 0x54, 0x41, 0x47];

// Address prefixes
pub const MAINNET_ADDRESS_PREFIX: &str = "tang";
pub const TESTNET_ADDRESS_PREFIX: &str = "ttang";

// Time rules
pub const MAX_FUTURE_BLOCK_TIME: u64 = 120;
