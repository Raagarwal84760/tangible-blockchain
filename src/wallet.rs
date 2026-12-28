
use bech32::{ToBase32, Variant};
use k256::ecdsa::SigningKey;
use k256::elliptic_curve::rand_core::OsRng;
use ripemd::Ripemd160;
use sha2::{Digest, Sha256};

pub enum Network {
    Mainnet,
    Testnet,
}

/// Generate a cryptographically random wallet key.
pub fn generate_wallet() -> SigningKey {
    SigningKey::random(&mut OsRng)
}

/// Convert private key to hexadecimal.
/// Never expose this in a real wallet.
pub fn private_key_hex(key: &SigningKey) -> String {
    key.to_bytes()
        .iter()
        .map(|byte| format!("{:02x}", byte))
        .collect()
}

/// Convert public key to hexadecimal.
pub fn public_key_hex(key: &SigningKey) -> String {
    key.verifying_key()
        .to_encoded_point(false)
        .as_bytes()
        .iter()
        .map(|byte| format!("{:02x}", byte))
        .collect()
}

/// Generate a Tangible Bech32m wallet address.
pub fn wallet_address(
    key: &SigningKey,
    network: Network,
) -> String {
    let public_key = key.verifying_key()
        .to_encoded_point(false);

    // SHA-256 of the public key.
    let sha_hash = Sha256::digest(public_key.as_bytes());

    // RIPEMD-160 of the SHA-256 result.
    let public_key_hash = Ripemd160::digest(sha_hash);

    let hrp = match network {
        Network::Mainnet => "tang",
        Network::Testnet => "ttang",
    };

    bech32::encode(
        hrp,
        public_key_hash.to_base32(),
        Variant::Bech32m,
    )
    .expect("Failed to generate Tangible wallet address")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_wallet_keys() {
        let wallet = generate_wallet();

        assert_eq!(wallet.to_bytes().len(), 32);
        assert_eq!(
            wallet.verifying_key()
                .to_encoded_point(false)
                .as_bytes()
                .len(),
            65
        );
    }

    #[test]
    fn generates_different_wallet_keys() {
        let wallet1 = generate_wallet();
        let wallet2 = generate_wallet();

        assert_ne!(wallet1.to_bytes(), wallet2.to_bytes());
    }

    #[test]
    fn generates_mainnet_address() {
        let wallet = generate_wallet();

        let address = wallet_address(
            &wallet,
            Network::Mainnet,
        );

        assert!(address.starts_with("tang1"));
    }

    #[test]
    fn generates_testnet_address() {
        let wallet = generate_wallet();

        let address = wallet_address(
            &wallet,
            Network::Testnet,
        );

        assert!(address.starts_with("ttang1"));
    }
}
