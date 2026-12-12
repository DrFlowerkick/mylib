// tools for mod mathematics

/// extended greatest common divider for integer
/// If gcd(a, b) == 1, than x can be used to calculate the inverse of a mod b:
/// inv_a_mod_b = x mod b
/// if only positive remainder is required, use rem_euclid() instead of % for mod
pub fn egcd(a: i64, b: i64) -> (i64, i64, i64) {
    let (gcd, x, y) = egcd_i128(a as i128, b as i128);
    (gcd as i64, x as i64, y as i64)
}

pub fn egcd_i128(a: i128, b: i128) -> (i128, i128, i128) {
    if b == 0 {
        (a, 1, 0)
    } else {
        let (g, x, y) = egcd_i128(b, a % b);
        (g, y, x - (a / b) * y)
    }
}

/// modinv calculate the first inverse of a mod m
pub fn modinv(a: i64, m: i64) -> Option<i64> {
    modinv_i128(a as i128, m as i128).map(|r| r as i64)
}
pub fn modinv_i128(a: i128, m: i128) -> Option<i128> {
    let (g, x, _) = egcd_i128(a, m);
    if g != 1 && g != -1 {
        return None;
    }
    Some(x.rem_euclid(m))
}

/// modpow: calculate (base^exp) % mod
/// (base^exp) % modulus, iterative, O(log exp).
/// Warning: big values of exp and modulus may result in overflow errors
pub fn modpow(base: i64, exp: i64, modulus: i64) -> Option<i64> {
    modpow_i128(base as i128, exp as i128, modulus as i128).map(|r| r as i64)
}

// If modpow_i128() returns None, than the numbers become to big to fit into i128.
// In this case use crate num-bigint, which provides modpow (and modinv).
// To convert to and from rust primitives like i128 to BigIt or BigUInt and back
// to rust primitives, use crate num-traits with traits FromPrimitive and ToPrimitive.
pub fn modpow_i128(mut base: i128, mut exp: i128, modulus: i128) -> Option<i128> {
    if modulus == 1 {
        return Some(0);
    }
    let mut result = 1 % modulus;
    base %= modulus;

    while exp > 0 {
        if (exp & 1) == 1 {
            result = result.checked_mul(base)? % modulus;
        }
        base = base.checked_mul(base)? % modulus;
        exp >>= 1;
    }
    Some(result)
}
