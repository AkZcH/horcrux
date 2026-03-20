use clap::{Parser, Subcommand};
use horcrux_core::{Field, Share, reconstruct_secret};
use reqwest::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{collections::HashSet, time::Duration};

#[derive(Debug, Parser)]
#[command(name = "horcrux-cli")]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Unlock {
        #[arg(long)]
        k: usize,

        #[arg(long)]
        epoch: u64,

        #[arg(long)]
        holders: String,
    },
}

#[derive(Debug, Deserialize)]
struct ShareResponse {
    epoch: u64,
    x: u128,
    y: u128,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    match args.command {
        Command::Unlock { k, epoch, holders } => unlock(k, epoch, &holders).await,
    }
}

async fn unlock(k: usize, epoch: u64, holders: &str) {
    let holders: Vec<&str> = holders.split(',').filter(|holder| !holder.is_empty()).collect();
    let client = Client::new();
    let mut shares = Vec::new();

    for url in holders {
        let endpoint = format!("{url}/share?epoch={epoch}");

        let response = client
            .get(&endpoint)
            .timeout(Duration::from_secs(2))
            .send()
            .await;

        if let Ok(http_response) = response {
            if let Ok(share) = http_response.json::<ShareResponse>().await {
                if share.epoch == epoch {
                    shares.push(Share {
                        x: share.x,
                        y: share.y,
                    });
                }
            }
        }
    }

    let mut seen = HashSet::new();
    shares.retain(|share| seen.insert(share.x));

    if shares.len() < k {
        println!("UNLOCK FAILED");
        println!("reason: INSUFFICIENT_SHARES");
        return;
    }

    let field = Field::new(1613);

    match reconstruct_secret(&shares[..k], &field) {
        Ok(secret) => {
            let mut hasher = Sha256::new();
            hasher.update(secret.to_be_bytes());
            let hash = hasher.finalize();

            println!("UNLOCK SUCCESS");
            println!("hash: {:x}", hash);
            println!("shares_used: {}", k);
        }
        Err(_) => {
            println!("UNLOCK FAILED");
            println!("reason: RECONSTRUCTION_ERROR");
        }
    }
}
