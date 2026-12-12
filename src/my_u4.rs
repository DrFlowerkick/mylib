// four bit datatype

use std::{
    fmt,
    ops::{
        Add, AddAssign, BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not, Shl,
        ShlAssign, Shr, ShrAssign,
    },
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct U4(u8);

impl U4 {
    const MASK: u8 = 0x0F;
    pub fn new(v: u8) -> Self {
        // cut off upper 4 bit
        U4(v & Self::MASK)
    }
    pub fn get(&self) -> u8 {
        self.0
    }
    pub fn count_ones(&self) -> u32 {
        self.0.count_ones()
    }
    pub fn count_zeros(&self) -> u32 {
        self.0.count_zeros()
    }
    pub fn rotate_left(&self, mut n: u32) -> U4 {
        n %= 4;
        let left = *self << n;
        let right = *self >> (4 - n);
        left + right
    }
    pub fn rotate_right(&self, mut n: u32) -> U4 {
        n %= 4;
        let left = *self << (4 - n);
        let right = *self >> n;
        left + right
    }
}

impl Add for U4 {
    type Output = U4;
    fn add(self, o: Self) -> Self::Output {
        U4::new(self.0 + o.0)
    }
}

impl AddAssign for U4 {
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}

impl BitAnd for U4 {
    type Output = U4;
    fn bitand(self, o: U4) -> U4 {
        U4(self.0 & o.0)
    }
}

impl BitAndAssign for U4 {
    fn bitand_assign(&mut self, o: Self) {
        *self = *self & o;
    }
}

impl BitOr for U4 {
    type Output = U4;
    fn bitor(self, o: U4) -> U4 {
        U4(self.0 | o.0)
    }
}

impl BitOrAssign for U4 {
    fn bitor_assign(&mut self, o: Self) {
        *self = *self | o;
    }
}

impl BitXor for U4 {
    type Output = U4;
    fn bitxor(self, o: Self) -> Self::Output {
        U4(self.0 ^ o.0)
    }
}

impl BitXorAssign for U4 {
    fn bitxor_assign(&mut self, o: Self) {
        *self = *self ^ o
    }
}

impl Not for U4 {
    type Output = U4;
    fn not(self) -> Self::Output {
        U4::new(!self.0)
    }
}

impl Shl<u32> for U4 {
    type Output = U4;
    fn shl(self, n: u32) -> U4 {
        // use new() to reuse MASK code
        U4::new(self.0.checked_shl(n).unwrap_or(0))
    }
}

impl ShlAssign<u32> for U4 {
    fn shl_assign(&mut self, n: u32) {
        *self = *self << n;
    }
}

impl Shr<u32> for U4 {
    type Output = U4;
    fn shr(self, n: u32) -> U4 {
        U4(self.0.checked_shr(n).unwrap_or(0))
    }
}

impl ShrAssign<u32> for U4 {
    fn shr_assign(&mut self, n: u32) {
        *self = *self >> n;
    }
}

impl From<U4> for u8 {
    fn from(v: U4) -> u8 {
        v.0
    }
}

impl TryFrom<u8> for U4 {
    type Error = U4Error;

    fn try_from(v: u8) -> Result<Self, U4Error> {
        if v <= Self::MASK {
            Ok(U4(v))
        } else {
            Err(U4Error::OutOfRange(v))
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum U4Error {
    OutOfRange(u8),
}

impl fmt::Display for U4Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            U4Error::OutOfRange(v) => {
                write!(f, "value {v} does not fit into 4 bits (max 15)")
            }
        }
    }
}

impl std::error::Error for U4Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rotation() {
        let three = U4::new(0b0011);
        assert_eq!(three.rotate_left(3), U4::new(0b1001));

        let five = U4::new(0b0101);
        assert_eq!(five.rotate_right(1), U4::new(0b1010));
    }
}
