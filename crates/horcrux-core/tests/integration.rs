use horcrux_core::{Field, Share, reconstruct_secret, split_secret};
use sha2::{Digest, Sha256};
use std::io::{self, Write};

#[test]
fn e2e_random_subset() {
    let field = Field::new(1613);
    let secret = 789u128;

    let shares = split_secret(secret, 3, 5, &field);

    // simulate picking non-sequential shares
    let subset = vec![
        shares[1].clone(),
        shares[3].clone(),
        shares[4].clone(),
    ];

    let recovered =
        reconstruct_secret(&subset, &field).unwrap();

    assert_eq!(recovered, secret);
}


#[test]
fn fails_with_insufficient_shares() {
    let field = Field::new(1613);
    let secret = 456u128;

    let shares = split_secret(secret, 3, 5, &field);

    let subset = &shares[..2]; // k-1

    let recovered =
        reconstruct_secret(subset, &field).unwrap();

    assert_ne!(recovered, secret);
}

#[test]
fn order_does_not_matter() {
    let field = Field::new(1613);
    let secret = 321u128;

    let shares = split_secret(secret, 3, 5, &field);

    let subset1 = vec![shares[0].clone(), shares[1].clone(), shares[2].clone()];
    let subset2 = vec![shares[2].clone(), shares[0].clone(), shares[1].clone()];

    let r1 = reconstruct_secret(&subset1, &field).unwrap();
    let r2 = reconstruct_secret(&subset2, &field).unwrap();

    assert_eq!(r1, r2);
}

#[test]
fn reconstructs_from_explicit_subset() {
    let field = Field::new(1613);

    let subset = vec![
        Share { x: 1, y: 135 },
        Share { x: 3, y: 119 },
        Share { x: 5, y: 1125 },
    ];

    let recovered = reconstruct_secret(&subset, &field).unwrap();
    println!("{}", recovered);

    assert_eq!(recovered, 123);
}

#[test]
fn demo_reconstruction_output() {
    let field = Field::new(1613);
    let secret = 999u128;

    let shares = split_secret(secret, 3, 5, &field);
    let recovered = reconstruct_secret(&shares[..3], &field).unwrap();

    let mut hasher = Sha256::new();
    hasher.update(recovered.to_be_bytes());
    let digest = hasher.finalize();

    println!("UNLOCK SUCCESS");
    println!("hash: {:x}", digest);
    println!("shares_used: 3");

    assert_eq!(recovered, secret);
}

#[test]
#[ignore = "interactive demo; run with -- --ignored --nocapture --test-threads=1"]
fn demo_reconstruction_with_user_input() {
    let field = Field::new(1613);
    let secret = prompt_secret(field.p);

    let shares = split_secret(secret, 3, 5, &field);
    let recovered = reconstruct_secret(&shares[..3], &field).unwrap();

    let mut hasher = Sha256::new();
    hasher.update(recovered.to_be_bytes());
    let digest = hasher.finalize();

    println!("UNLOCK SUCCESS");
    println!("hash: {:x}", digest);
    println!("shares_used: 3");

    assert_eq!(recovered, secret);
}

fn prompt_secret(max_exclusive: u128) -> u128 {
    loop {
        print!("Enter a demo secret (0-{}): ", max_exclusive - 1);
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<u128>() {
            Ok(value) if value < max_exclusive => return value,
            _ => {
                println!(
                    "Please enter a valid unsigned integer smaller than {}.",
                    max_exclusive
                );
            }
        }
    }
}
