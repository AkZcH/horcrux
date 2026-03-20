#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Share {
    pub x: u128,
    pub y: u128,
}

use rand::Rng;
use crate::Field;

pub fn split_secret(
    secret: u128,
    k: usize,
    n: usize,
    field: &Field,
) -> Vec<Share> {
    assert!(k <= n);
    assert!(secret < field.p);

    let mut rng = rand::thread_rng();

    // Polynomial coefficients: a0 = secret
    let mut coeffs = Vec::with_capacity(k);
    coeffs.push(secret);

    for _ in 1..k {
        coeffs.push(rng.gen_range(0..field.p));
    }

    // Evaluate polynomial at x = 1..=n
    (1..=n as u128)
        .map(|x| {
            let mut y = 0u128;
            let mut power = 1u128;

            for &coeff in &coeffs {
                y = field.add(y, field.mul(coeff, power));
                power = field.mul(power, x);
            }

            Share { x, y }
        })
        .collect()
}
