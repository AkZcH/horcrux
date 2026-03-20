use horcrux_core::{Field, split_secret, reconstruct_secret};
use proptest::prelude::*;

proptest! {
    #[test]
    fn any_k_reconstructs_secret(
        secret in 1u128..1000,
        k in 2usize..5,
        n in 2usize..7,
    ) {
        prop_assume!(k <= n);

        let field = Field::new(1613);
        let shares = split_secret(secret, k, n, &field);

        let recovered =
    reconstruct_secret(&shares[..k], &field).unwrap();

prop_assert_eq!(recovered, secret);


        prop_assert_eq!(recovered, secret);
    }
}
