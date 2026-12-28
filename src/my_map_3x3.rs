// simple minimap, mainly used in TicTacToe

use std::convert::TryFrom;
use std::fmt::Display;
use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Not};

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, Default)]
pub enum CellIndex3x3 {
    #[default]
    TL = 0,
    TM = 1,
    TR = 2,
    ML = 3,
    MM = 4,
    MR = 5,
    BL = 6,
    BM = 7,
    BR = 8,
}

impl CellIndex3x3 {
    pub const ALL_CELLS: [CellIndex3x3; 9] = [
        CellIndex3x3::TL,
        CellIndex3x3::TM,
        CellIndex3x3::TR,
        CellIndex3x3::ML,
        CellIndex3x3::MM,
        CellIndex3x3::MR,
        CellIndex3x3::BL,
        CellIndex3x3::BM,
        CellIndex3x3::BR,
    ];

    pub fn cell_weight(&self) -> f32 {
        match self {
            CellIndex3x3::MM => 4.0,
            CellIndex3x3::TL | CellIndex3x3::TR | CellIndex3x3::BL | CellIndex3x3::BR => 3.0,
            CellIndex3x3::TM | CellIndex3x3::ML | CellIndex3x3::MR | CellIndex3x3::BM => 2.0,
        }
    }

    pub fn to_bit(&self) -> u16 {
        1 << *self as u32
    }
    pub fn from_bit(bit: u16) -> Self {
        match bit {
            0b000_000_001 => CellIndex3x3::TL,
            0b000_000_010 => CellIndex3x3::TM,
            0b000_000_100 => CellIndex3x3::TR,
            0b000_001_000 => CellIndex3x3::ML,
            0b000_010_000 => CellIndex3x3::MM,
            0b000_100_000 => CellIndex3x3::MR,
            0b001_000_000 => CellIndex3x3::BL,
            0b010_000_000 => CellIndex3x3::BM,
            0b100_000_000 => CellIndex3x3::BR,
            _ => panic!("invalid bit"),
        }
    }
}

impl From<CellIndex3x3> for usize {
    fn from(cell: CellIndex3x3) -> Self {
        cell as usize
    }
}

impl TryFrom<usize> for CellIndex3x3 {
    type Error = ();
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(CellIndex3x3::TL),
            1 => Ok(CellIndex3x3::TM),
            2 => Ok(CellIndex3x3::TR),
            3 => Ok(CellIndex3x3::ML),
            4 => Ok(CellIndex3x3::MM),
            5 => Ok(CellIndex3x3::MR),
            6 => Ok(CellIndex3x3::BL),
            7 => Ok(CellIndex3x3::BM),
            8 => Ok(CellIndex3x3::BR),
            _ => Err(()),
        }
    }
}

// (row, column)
impl TryFrom<(u8, u8)> for CellIndex3x3 {
    type Error = ();
    fn try_from(value: (u8, u8)) -> Result<Self, Self::Error> {
        match value {
            (0, 0) => Ok(CellIndex3x3::TL),
            (0, 1) => Ok(CellIndex3x3::TM),
            (0, 2) => Ok(CellIndex3x3::TR),
            (1, 0) => Ok(CellIndex3x3::ML),
            (1, 1) => Ok(CellIndex3x3::MM),
            (1, 2) => Ok(CellIndex3x3::MR),
            (2, 0) => Ok(CellIndex3x3::BL),
            (2, 1) => Ok(CellIndex3x3::BM),
            (2, 2) => Ok(CellIndex3x3::BR),
            _ => Err(()),
        }
    }
}

impl From<CellIndex3x3> for (u8, u8) {
    fn from(cell: CellIndex3x3) -> Self {
        match cell {
            CellIndex3x3::TL => (0, 0),
            CellIndex3x3::TM => (0, 1),
            CellIndex3x3::TR => (0, 2),
            CellIndex3x3::ML => (1, 0),
            CellIndex3x3::MM => (1, 1),
            CellIndex3x3::MR => (1, 2),
            CellIndex3x3::BL => (2, 0),
            CellIndex3x3::BM => (2, 1),
            CellIndex3x3::BR => (2, 2),
        }
    }
}

impl Display for CellIndex3x3 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CellIndex3x3::TL => write!(f, "TL"),
            CellIndex3x3::TM => write!(f, "TM"),
            CellIndex3x3::TR => write!(f, "TR"),
            CellIndex3x3::ML => write!(f, "ML"),
            CellIndex3x3::MM => write!(f, "MM"),
            CellIndex3x3::MR => write!(f, "MR"),
            CellIndex3x3::BL => write!(f, "BL"),
            CellIndex3x3::BM => write!(f, "BM"),
            CellIndex3x3::BR => write!(f, "BR"),
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct MyMap3x3<T> {
    cells: [T; 9],
}

impl<T: Default + Clone + Copy> MyMap3x3<T> {
    pub fn new() -> Self {
        MyMap3x3 {
            cells: [T::default(); 9],
        }
    }
    pub fn init(value: T) -> Self {
        MyMap3x3 { cells: [value; 9] }
    }
    pub fn get_cell(&self, index: CellIndex3x3) -> &T {
        &self.cells[usize::from(index)]
    }
    pub fn get_cell_mut(&mut self, index: CellIndex3x3) -> &mut T {
        &mut self.cells[usize::from(index)]
    }
    pub fn set_cell(&mut self, index: CellIndex3x3, value: T) {
        self.cells[usize::from(index)] = value;
    }
    pub fn set_all_cells(&mut self, value: T) {
        self.cells = [value; 9];
    }
    pub fn iterate(&self) -> impl Iterator<Item = (CellIndex3x3, &T)> {
        self.cells
            .iter()
            .enumerate()
            .map(|(i, cell)| (CellIndex3x3::try_from(i).unwrap(), cell))
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct MyBitMap3x3(pub u16);

impl MyBitMap3x3 {
    pub const ONES: MyBitMap3x3 = MyBitMap3x3(0b111_111_111);
    pub const TOP: MyBitMap3x3 = MyBitMap3x3(0b000_000_111);
    pub const MLR: MyBitMap3x3 = MyBitMap3x3(0b000_111_000);
    pub const BOTTOM: MyBitMap3x3 = MyBitMap3x3(0b111_000_000);
    pub const LEFT: MyBitMap3x3 = MyBitMap3x3(0b001_001_001);
    pub const MTB: MyBitMap3x3 = MyBitMap3x3(0b010_010_010);
    pub const RIGHT: MyBitMap3x3 = MyBitMap3x3(0b100_100_100);
    pub const TLBR: MyBitMap3x3 = MyBitMap3x3(0b100_010_001);
    pub const TRBL: MyBitMap3x3 = MyBitMap3x3(0b001_010_100);
    pub const SCORE_LINES: [MyBitMap3x3; 8] = [
        Self::TOP,
        Self::MLR,
        Self::BOTTOM,
        Self::LEFT,
        Self::MTB,
        Self::RIGHT,
        Self::TLBR,
        Self::TRBL,
    ];

    pub fn new() -> Self {
        MyBitMap3x3::default()
    }
    pub fn get_cell(&self, index: CellIndex3x3) -> bool {
        let mask = index.to_bit();
        self.0 & mask == mask
    }
    pub fn set_cell(&mut self, index: CellIndex3x3) {
        self.0 |= index.to_bit();
    }
    pub fn unset_cell(&mut self, index: CellIndex3x3) {
        self.0 &= !index.to_bit();
    }
}

impl BitAnd for MyBitMap3x3 {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl BitAndAssign for MyBitMap3x3 {
    fn bitand_assign(&mut self, rhs: Self) {
        *self = *self & rhs;
    }
}

impl BitOr for MyBitMap3x3 {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for MyBitMap3x3 {
    fn bitor_assign(&mut self, rhs: Self) {
        *self = *self | rhs;
    }
}

impl Not for MyBitMap3x3 {
    type Output = Self;

    fn not(self) -> Self::Output {
        Self(!self.0)
    }
}
