
mod block;

use block::{Block, Transaction};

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

    println!("\nBlock structure initialized:");
    println!("{:#?}", genesis_candidate);

    println!("\nTangible development node initialized.");
}
