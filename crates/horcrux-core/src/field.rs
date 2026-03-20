#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field {
    pub p: u128,
}

impl Field {
    pub fn new(p: u128) -> Self {
        assert!(p > 2, "prime too small");
        Field { p }
    }

    #[inline]
    pub fn add(&self, a: u128, b: u128) -> u128 {
        (a + b) % self.p
    }

    #[inline]
    pub fn sub(&self, a: u128, b: u128) -> u128 {
        (a + self.p - b % self.p) % self.p
    }

    #[inline]
    pub fn mul(&self, a: u128, b: u128) -> u128 {
        (a * b) % self.p
    }

    pub fn inv(&self, a: u128) -> u128 {
        // Extended Euclidean Algorithm
        let mut t: i128 = 0;
        let mut new_t: i128 = 1;
        let mut r: i128 = self.p as i128;
        let mut new_r: i128 = a as i128;

        while new_r != 0 {
            let q = r / new_r;
            (t, new_t) = (new_t, t - q * new_t);
            (r, new_r) = (new_r, r - q * new_r);
        }

        assert!(r == 1, "element not invertible");

        if t < 0 {
            t += self.p as i128;
        }
        t as u128
    }
}
