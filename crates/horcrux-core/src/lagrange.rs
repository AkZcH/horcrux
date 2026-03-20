use crate::{Field, Share};
use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq)]
pub enum ReconstructError {
    EmptyInput,
    DuplicateX,
    NonInvertibleDenominator,
}

pub fn reconstruct_secret(
    shares: &[Share],
    field: &Field,
) -> Result<u128, ReconstructError> {
    if shares.is_empty() {
        return Err(ReconstructError::EmptyInput);
    }

    // Check for duplicate x values
    let mut seen = HashSet::new();
    for s in shares {
        if !seen.insert(s.x) {
            return Err(ReconstructError::DuplicateX);
        }
    }

    let k = shares.len();
    let mut secret = 0u128;

    for i in 0..k {
        let xi = shares[i].x;
        let yi = shares[i].y;

        let mut num = 1u128;
        let mut den = 1u128;

        for j in 0..k {
            if i == j {
                continue;
            }
            let xj = shares[j].x;

            num = field.mul(num, field.sub(0, xj));
            den = field.mul(den, field.sub(xi, xj));
        }

        if den == 0 {
            return Err(ReconstructError::NonInvertibleDenominator);
        }

        let lagrange_coeff =
            field.mul(num, field.inv(den));

        secret = field.add(secret, field.mul(yi, lagrange_coeff));
    }

    Ok(secret)
}
