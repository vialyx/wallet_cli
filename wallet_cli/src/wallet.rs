use ed25519_dalek::{SigningKey, VerifyingKey, Signature, Signer, Verifier};
use rand::rngs::OsRng;

pub struct Wallet {
    signing_key: SigningKey,
    pub verifying_key: VerifyingKey,
}

impl Wallet {
    pub fn generate() -> Self {
        let signing_key = SigningKey::generate(&mut OsRng);
        let verifying_key = signing_key.verifying_key();

        Self {
            signing_key,
            verifying_key,
        }
    }

    pub fn sign(&self, message: &[u8]) -> Signature {
        self.signing_key.sign(message)
    }

    pub fn verify(
        verifying_key: &VerifyingKey,
        message: &[u8],
        signature: &Signature,
    ) -> bool {
        verifying_key.verify(message, signature).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wallet_generates_keys() {
        let wallet = Wallet::generate();

        // Public key should exist and be usable
        let message = b"test message";
        let sig = wallet.sign(message);

        assert!(
            Wallet::verify(&wallet.verifying_key, message, &sig),
            "Generated keys should sign and verify correctly"
        );
    }

    #[test]
    fn sign_and_verify_success() {
        let wallet = Wallet::generate();
        let message = b"hello blockchain";

        let signature = wallet.sign(message);

        assert!(
            Wallet::verify(&wallet.verifying_key, message, &signature),
            "Signature should verify for the original message"
        );
    }

    #[test]
    fn verify_fails_for_modified_message() {
        let wallet = Wallet::generate();

        let original_message = b"original message";
        let tampered_message = b"tampered message";

        let signature = wallet.sign(original_message);

        assert!(
            !Wallet::verify(&wallet.verifying_key, tampered_message, &signature),
            "Verification should fail for modified message"
        );
    }

    #[test]
    fn verify_fails_for_wrong_key() {
        let wallet1 = Wallet::generate();
        let wallet2 = Wallet::generate();

        let message = b"secure message";
        let signature = wallet1.sign(message);

        assert!(
            !Wallet::verify(&wallet2.verifying_key, message, &signature),
            "Verification should fail with wrong public key"
        );
    }

    #[test]
    fn verify_fails_for_modified_signature() {
        let wallet = Wallet::generate();
        let message = b"attack at dawn";

        let mut signature = wallet.sign(message);

        // Flip one byte in the signature
        let sig_bytes = signature.to_bytes();
        let mut corrupted = sig_bytes;
        corrupted[0] ^= 0xff;

        signature = Signature::from_bytes(&corrupted);

        assert!(
            !Wallet::verify(&wallet.verifying_key, message, &signature),
            "Verification should fail for modified signature"
        );
    }
}

