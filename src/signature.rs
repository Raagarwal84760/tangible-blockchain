
use k256::ecdsa::{
    signature::Verifier,
    Signature,
    VerifyingKey,
};

/// Verify a transaction signature using a secp256k1 public key.
pub fn verify_signature(
    public_key_bytes: &[u8],
    message: &[u8],
    signature_bytes: &[u8],
) -> bool {
    let verifying_key = match VerifyingKey::from_sec1_bytes(public_key_bytes) {
        Ok(key) => key,
        Err(_) => return false,
    };

    let signature = match Signature::from_slice(signature_bytes) {
        Ok(sig) => sig,
        Err(_) => return false,
    };

    verifying_key.verify(message, &signature).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use k256::ecdsa::{
        signature::Signer,
        SigningKey,
    };

    #[test]
    fn verifies_valid_signature() {
        let signing_key = SigningKey::from_bytes((&[7u8; 32]).into())
            .unwrap();

        let verifying_key = signing_key.verifying_key();
        let message = b"Tangible transaction test";

        let signature: Signature = signing_key.sign(message);

        assert!(verify_signature(
            verifying_key.to_encoded_point(false).as_bytes(),
            message,
            signature.to_bytes().as_slice(),
        ));
    }

    #[test]
    fn rejects_invalid_signature() {
        let signing_key = SigningKey::from_bytes((&[7u8; 32]).into())
            .unwrap();

        let verifying_key = signing_key.verifying_key();
        let message = b"Tangible transaction test";

        let signature: Signature = signing_key.sign(message);
        let wrong_message = b"Wrong transaction";

        assert!(!verify_signature(
            verifying_key.to_encoded_point(false).as_bytes(),
            wrong_message,
            signature.to_bytes().as_slice(),
        ));
    }
}
