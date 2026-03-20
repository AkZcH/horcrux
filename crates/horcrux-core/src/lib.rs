pub mod api;
pub mod field;
pub mod lagrange;
pub mod shamir;

pub use api::{
    EpochShare,
    GetShareQuery,
    RefreshShareRequest,
    RefreshShareResponse,
    ShareValidationError,
};
pub use field::Field;
pub use lagrange::reconstruct_secret;
pub use shamir::{Share, split_secret};


#[test]
fn test_split_and_reconstruct() {
    let field = Field::new(1613);
    let secret = 123u128;

    let shares = split_secret(secret, 3, 5, &field);

    let recovered =
    reconstruct_secret(&shares[..3], &field).unwrap();


    assert_eq!(recovered, secret);
}
