
mod block;
mod hash;

use block::{Block, Transaction};
use hash::{hash_block_header, to_hex};

fn main() {
    println!("================================");
    println!("       TANGIBLE BLOCKCHAIN");
    println!("================================");

    println!("Coin: Tangible");
    println!("Ticker: TANG");
    println!("Version: 0.1.0");

    let genesis_candidate = Block::new(
        0,
        [0; 32],
        Vec::<Transaction>::new(),
        0,
    );

    let block_hash = hash_block_header(&genesis_candidate.header);

    println!("\nBlock height: {}", genesis_candidate.header.height);
    println!("Block hash: {}", to_hex(&block_hash));

    println!("\nTangible development node initialized.");
}
