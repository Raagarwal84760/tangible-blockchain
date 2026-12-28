
mod block;
mod chain;
mod hash;

use block::{Block, Transaction};
use chain::Chain;
use hash::to_hex;

fn main() {
    println!("================================");
    println!("       TANGIBLE BLOCKCHAIN");
    println!("================================");

    let genesis = Block::new(
        0,
        [0; 32],
        Vec::<Transaction>::new(),
        0,
    );

    let mut blockchain = Chain::new(genesis)
        .expect("Could not create genesis chain");

    println!("Ticker: TANG");
    println!("Version: 0.1.0");
    println!("Blockchain initialized!");

    println!("Current height: {}", blockchain.height());
    println!("Block count: {}", blockchain.block_count());

    println!(
        "Latest block hash: {}",
        to_hex(&blockchain.latest_hash())
    );

    println!("\nTangible development node ready.");
}
