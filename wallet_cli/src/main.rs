use clap::{Parser, Subcommand};
use hex::{decode, encode};
use ed25519_dalek::Signature; // ✅ FIX

mod wallet;
use wallet::Wallet;

#[derive(Parser)]
#[command(name = "wallet")]
#[command(about = "Simple Ed25519 Wallet CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Generate,
    Sign {
        message: String,
    },
    Verify {
        message: String,
        signature_hex: String,
        public_key_hex: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Generate => {
            let wallet = Wallet::generate();

            println!("Public Key:");
            println!("{}", encode(wallet.verifying_key.to_bytes()));
            println!("\n⚠️ Private key lives only in memory for demo purposes");
        }

        Commands::Sign { message } => {
            let wallet = Wallet::generate();
            let signature = wallet.sign(message.as_bytes());

            println!("Message:");
            println!("{}", message);
            println!("\nSignature:");
            println!("{}", encode(signature.to_bytes()));
            println!("\nPublic Key:");
            println!("{}", encode(wallet.verifying_key.to_bytes()));
        }

        Commands::Verify {
            message,
            signature_hex,
            public_key_hex,
        } => {
            let sig_bytes = decode(signature_hex).expect("Invalid signature hex");
            let pk_bytes = decode(public_key_hex).expect("Invalid public key hex");

            let signature = Signature::from_bytes(&sig_bytes.try_into().unwrap());
            let verifying_key =
                ed25519_dalek::VerifyingKey::from_bytes(&pk_bytes.try_into().unwrap()).unwrap();

            let valid = Wallet::verify(&verifying_key, message.as_bytes(), &signature);
            println!("Signature valid: {}", valid);
        }
    }
}
