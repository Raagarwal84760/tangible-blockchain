
mod block;
mod chain;
mod hash;
mod merkle;
mod signature;
mod wallet;
mod validation;
mod utxo;

use block::{Block, Transaction};
use chain::Chain;
use hash::to_hex;
use merkle::{
    merkle_root,
    serialize_transaction,
    transaction_id,
};
use signature::{sign_message, verify_signature};
use wallet::{
    generate_wallet,
    public_key_hex,
    wallet_address,
    Network,
};
use validation::validate_transaction;

fn main() {
    println!("================================");
    println!("       TANGIBLE BLOCKCHAIN");
    println!("================================");

    println!("Coin: Tangible");
    println!("Ticker: TANG");
    println!("Version: 0.1.0");
    println!("Network: Development");

    // STEP 1: Generate wallet FIRST.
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

    // STEP 2: Check invalid signature rejection.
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

    // STEP 3: Create sample transactions.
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
    // Calculate transaction IDs.
let mut transactions = transactions;

for tx in transactions.iter_mut() {
    tx.id = transaction_id(tx);
}

println!("\nTransaction IDs generated:");

for tx in &transactions {
    println!("{}", to_hex(&tx.id));
}

    // STEP 4: Serialize the first transaction.
    let transaction_bytes =
        serialize_transaction(&transactions[0]);

    // STEP 5: Sign the transaction using the wallet.
    let transaction_signature =
        sign_message(&wallet, &transaction_bytes);

    // STEP 6: Get the public key.
    let public_key = wallet
        .verifying_key()
        .to_encoded_point(false);

    // STEP 7: Verify the transaction signature.
    let signature_valid = verify_signature(
        public_key.as_bytes(),
        &transaction_bytes,
        &transaction_signature,
    );

    println!(
        "\nTransaction signature: {}",
        if signature_valid {
            "VALID"
        } else {
            "INVALID"
        }
    );
    // Validate the signed transaction.
match validate_transaction(
    &transactions[0],
    public_key.as_bytes(),
    &transaction_signature,
) {
    Ok(()) => println!("Transaction validation: PASSED"),
    Err(error) => println!("Transaction validation: FAILED - {}", error),
}

    // STEP 8: Create the genesis block.
    let mut genesis = Block::new(
        0,
        [0; 32],
        transactions,
        0,
    );

    // Calculate the transaction Merkle root.
    genesis.header.transaction_root =
        merkle_root(&genesis.transactions);

    // STEP 9: Initialize the blockchain.
    let blockchain = Chain::new(genesis)
        .expect("Failed to initialize Tangible blockchain");

    // STEP 10: Display blockchain information.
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
