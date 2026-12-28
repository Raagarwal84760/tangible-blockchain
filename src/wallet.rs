
use k256::ecdsa::SigningKey;
use k256::elliptic_curve::rand_core::OsRng;

/// Generate a new cryptographically random wallet key.
pub fn generate_wallet() -> SigningKey {
    SigningKey::random(&mut OsRng)
}

/// Return the private key as hexadecimal.
/// Never display or share this in a real wallet.
pub fn private_key_hex(key: &SigningKey) -> String {
    key.to_bytes()
        .iter()
        .map(|byte| format!("{:02x}", byte))
        .collect()
}

/// Return the uncompressed public key as hexadecimal.
pub fn public_key_hex(key: &SigningKey) -> String {
    let public_key = key.verifying_key();

    public_key
        .to_encoded_point(false)
        .as_bytes()
        .iter()
        .map(|byte| format!("{:02x}", byte))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_wallet_keys() {
        let wallet = generate_wallet();

        assert_eq!(wallet.to_bytes().len(), 32);
        assert_eq!(
            wallet.verifying_key().to_encoded_point(false).as_bytes().len(),
            65
        );
    }

    #[test]
    fn generated_wallets_have_different_private_keys() {
        let wallet1 = generate_wallet();
        let wallet2 = generate_wallet();

        assert_ne!(wallet1.to_bytes(), wallet2.to_bytes());
    }
}
