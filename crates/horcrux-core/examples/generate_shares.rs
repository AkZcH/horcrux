use horcrux_core::{Field, split_secret};

fn main() {
    let field = Field::new(1613);
    let secret = 123u128;

    let shares = split_secret(secret, 3, 5, &field);

    for share in shares {
        println!("x={} y={}", share.x, share.y);
    }
}
