use cosmos_client::signer::Signer;
use bip39::{Mnemonic, Language};
use rand::rngs::OsRng;
use rand::RngCore;
use std::fs::OpenOptions;
use std::io::Write;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        println!("Usage: cargo run -- <count> <prefix> <denom>");
        println!("Example: cargo run -- 10 cosmos uatom");
        return Ok(());
    }

    let count: usize = args[1].parse()?;
    let prefix = &args[2];
    let denom = &args[3];

    let addr_file = format!("{}_addresses.csv", prefix);
    let seed_file = format!("{}_seed_to_address.csv", prefix);

    let mut addr_out = OpenOptions::new()
        .write(true)
        .create(true)
        .append(true)
        .open(&addr_file)?;

    let mut seed_out = OpenOptions::new()
        .write(true)
        .create(true)
        .append(true)
        .open(&seed_file)?;

    for _ in 0..count {
        let (seed, addr) = generate_account(prefix, denom)?;
        writeln!(addr_out, "{}", addr)?;
        writeln!(seed_out, "{},{}", seed, addr)?;
    }

    println!("{} {} account(s) generated", count, prefix);
    println!("  {}_addresses.csv", prefix);
    println!("  {}_seed_to_address.csv", prefix);
    Ok(())
}

fn generate_account(prefix: &str, denom: &str) -> Result<(String, String), Box<dyn std::error::Error>> {    // generate 256 bits (32 bytes) of entropy for a 24-word mnemonic
    let mut entropy = [0u8; 32];
    let mut rng = OsRng;
    rng.fill_bytes(&mut entropy);
    let mnemonic = Mnemonic::from_entropy_in(Language::English, &entropy)?;
    let seed = mnemonic.to_string();

    let signer = Signer::from_mnemonic(
        &seed,
        prefix,
        denom,
        None,
        0,
        0,
    )?;

    let addr = signer.public_address.to_string();
    Ok((seed, addr))
}
