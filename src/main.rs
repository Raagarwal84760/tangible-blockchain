
mod block;
mod chain;
mod hash;
mod merkle;
mod signature;
mod wallet;

use block::{Block, Transaction};
use chain::Chain;
use hash::to_hex;
use merkle::{merkle_root, serialize_transaction};
use signature::{sign_message, verify_signature};
use wallet::{
    generate_wallet,
    public_key_hex,
    wallet_address,
    Network,
};

fn main() {
    println!("================================");
    println!("       TANGIBLE BLOCKCHAIN");
    println!("================================");

    println!("Coin: Tangible");
    println!("Ticker: TANG");
    println!("Version: 0.1.0");
    println!("Network: Development");
    let wallet = generate_wallet();

println!("\nTangible wallet generated.");

println!(
    "Public key: {}",
    public_key_hex(&wallet)
);

println!(
    "Testnet address: {}",
    wallet_address(&wallet, Network::Testnet)
);
    let wallet = generate_wallet();

println!("\nTangible wallet generated.");

println!(
    "Public key: {}",
    public_key_hex(&wallet)
);

    // Check that invalid signature data is rejected.
    let invalid_signature_rejected =
        !verify_signature(&[], &[], &[]);

    println!(
        "\nInvalid signature rejection: {}",
        if invalid_signature_rejected {
            "PASSED"
        } else {
            "FAILED"
        }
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
    
    // Serialize the first transaction.
    let transaction_bytes =
        serialize_transaction(&transactions[0]);

    // Sign the transaction using the wallet private key.
    let transaction_signature =
        sign_message(&wallet, &transaction_bytes);

    // Get the wallet's public key.
    let public_key = wallet
        .verifying_key()
        .to_encoded_point(false);

    // Verify the transaction signature.
    let signature_valid = verify_signature(
        public_key.as_bytes(),
        &transaction_bytes,
        &transaction_signature,
    );

    println!(
        "\nTransaction signature: {}",
        if signature_valid { "VALID" } else { "INVALID" }
    );


    // Create the genesis block.
    let mut genesis = Block::new(
        0,
        [0; 32],
        transactions,
        0,
    );

    // Calculate the transaction Merkle root.
    genesis.header.transaction_root =
        merkle_root(&genesis.transactions);

    // Initialize the blockchain.
    let blockchain = Chain::new(genesis)
        .expect("Failed to initialize Tangible blockchain");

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
