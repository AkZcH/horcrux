use horcrux_core::{Field, Share, reconstruct_secret};
use reqwest::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{collections::HashSet, time::Duration};

#[derive(Debug, Deserialize)]
struct ShareResponse {
    epoch: u64,
    x: u128,
    y: u128,
}

#[tokio::main]
async fn main() {
    let holders = vec![
        "http://127.0.0.1:3001",
        "http://127.0.0.1:3002",
        "http://127.0.0.1:3003",
        "http://127.0.0.1:3004",
        "http://127.0.0.1:3005",
    ];

    let k = 3;
    let epoch = 0;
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

        if shares.len() >= k {
            break;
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
