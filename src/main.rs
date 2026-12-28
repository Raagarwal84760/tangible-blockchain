
mod block;
mod chain;
mod hash;
mod merkle;

use block::{Block, Transaction};
use chain::Chain;
use hash::to_hex;
use merkle::merkle_root;

fn main() {
    println!("================================");
    println!("       TANGIBLE BLOCKCHAIN");
    println!("================================");

    let transactions = vec![
        Transaction {
            id: [0; 32],
            sender: "Alice".to_string(),
            recipient: "Bob".to_string(),
            amount: 100,
            fee: 1,
        },
        Transaction {
            id: [0; 32],
            sender: "Charlie".to_string(),
            recipient: "David".to_string(),
            amount: 50,
            fee: 1,
        },
    ];

    let mut genesis = Block::new(
        0,
        [0; 32],
        transactions,
        0,
    );

    genesis.header.transaction_root =
        merkle_root(&genesis.transactions);

    let blockchain = Chain::new(genesis)
        .expect("Could not create genesis chain");

    println!("Coin: TANG");
    println!("Blockchain height: {}", blockchain.height());

    println!(
        "Transaction Merkle root: {}",
        to_hex(&blockchain_latest_root(&blockchain))
    );

    println!("Tangible development node initialized.");
}

fn blockchain_latest_root(chain: &Chain) -> [u8; 32] {
    chain.latest_transaction_root()
}
