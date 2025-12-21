# Wallet CLI – ed25519 Digital Signatures (Week 10)

This project is a **minimal wallet-like implementation** demonstrating **asymmetric cryptography** using **ed25519** in Rust.

It is designed as a **learning project**, not a production wallet.

---

## 🎯 Learning Goals

- Understand asymmetric cryptography
- Generate public/private key pairs
- Sign messages using a private key
- Verify signatures using a public key
- Write cryptographic unit tests

---

## 🧠 Concepts Covered

- Digital signatures
- Key pairs (Signing / Verifying keys)
- Message integrity & authenticity
- Signature verification
- Negative cryptographic tests

---

## 📦 Tech Stack

- Rust (stable)
- `ed25519-dalek` v2
- `rand`
- Built-in Rust unit testing

---

## 🏗 Project Structure

```
src/
├── lib.rs      # Wallet logic
├── main.rs     # Optional CLI entry point
```

---

## 🔑 Wallet API

```rust
impl Wallet {
    pub fn generate() -> Self;
    pub fn sign(&self, message: &[u8]) -> Signature;
    pub fn verify(
        verifying_key: &VerifyingKey,
        message: &[u8],
        signature: &Signature,
    ) -> bool;
}
```

---

## 🧪 Unit Tests

The test suite validates:

- Key generation
- Valid signature verification
- Failure on:
  - Modified message
  - Modified signature
  - Wrong public key

Run tests with:

```bash
cargo test
```

---

## ▶️ Example Usage

```rust
let wallet = Wallet::generate();
let message = b"hello blockchain";

let signature = wallet.sign(message);

assert!(
    Wallet::verify(&wallet.verifying_key, message, &signature)
);
```

---

## ⚠️ Disclaimer

This project is for **educational purposes only**.
It does NOT include:
- Secure key storage
- Encryption at rest
- Mnemonics / HD wallets
- Replay protection

---

## 🚀 Next Enhancements

- Wallet persistence (save/load keys)
- Address derivation
- Signed transactions
- CLI commands (`wallet new`, `wallet sign`, `wallet verify`)
- Integration with a toy blockchain

---

## 📚 References

- https://docs.rs/ed25519-dalek
- https://ed25519.cr.yp.to/
- https://doc.rust-lang.org/book/ch11-03-test-organization.html
