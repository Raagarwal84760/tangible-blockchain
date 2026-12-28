
mod block;
mod chain;
mod hash;
mod merkle;
mod signature;

use block::{Block, Transaction};
use chain::Chain;
use hash::to_hex;
use merkle::merkle_root;
use signature::verify_signature;

fn main() {
    println!("================================");
    println!("       TANGIBLE BLOCKCHAIN");
    println!("================================");

    println!("Coin: Tangible");
    println!("Ticker: TANG");
    println!("Version: 0.1.0");
    println!("Network: Development");

    // Test that the signature verification module is connected.
    // Empty data is intentionally invalid, so this should return false.
    let signature_test = verify_signature(&[], &[], &[]);

    println!(
        "\nSignature verification module loaded: {}",
        !signature_test
    );

    // Create sample transactions.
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

    // Create genesis block.
    let mut genesis = Block::new(
        0,
        [0; 32],
        transactions,
        0,
    );

    // Calculate transaction Merkle root.
    genesis.header.transaction_root =
        merkle_root(&genesis.transactions);

    // Initialize blockchain.
    let blockchain = Chain::new(genesis)
        .expect("Failed to initialize blockchain");

    println!("\nGenesis block initialized.");

    println!(
        "Blockchain height: {}",
        blockchain.height()
    );

    println!(
        "Block count: {}",
        blockchain.block_count()
    );

    println!(
        "Transaction root: {}",
        to_hex(&blockchain.latest_transaction_root())
    );

    println!(
        "Block hash: {}",
        to_hex(&blockchain.latest_hash())
    );

    println!("\nTangible development node initialized.");
}
