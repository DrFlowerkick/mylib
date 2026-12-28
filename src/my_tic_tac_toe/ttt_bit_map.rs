// TicTacToe with bitmap

use super::{
    super::my_map_3x3::{CellIndex3x3, MyBitMap3x3},
    TicTacToeStatus,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct TTTBitMap {
    pub cells: MyBitMap3x3,
    pub owner: MyBitMap3x3,
}

impl std::fmt::Display for TTTBitMap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let get_char = |index: CellIndex3x3| -> char {
            if let Some(owner) = self.get_owner(index) {
                if owner { 'O' } else { 'X' }
            } else {
                ' '
            }
        };

        writeln!(f, "┌─┬─┬─┐")?;
        writeln!(
            f,
            "│{}│{}│{}│",
            get_char(CellIndex3x3::TL),
            get_char(CellIndex3x3::TM),
            get_char(CellIndex3x3::TR)
        )?;
        writeln!(f, "├─┼─┼─┤")?;
        writeln!(
            f,
            "│{}│{}│{}│",
            get_char(CellIndex3x3::ML),
            get_char(CellIndex3x3::MM),
            get_char(CellIndex3x3::MR)
        )?;
        writeln!(f, "├─┼─┼─┤")?;
        writeln!(
            f,
            "│{}│{}│{}│",
            get_char(CellIndex3x3::BL),
            get_char(CellIndex3x3::BM),
            get_char(CellIndex3x3::BR)
        )?;
        write!(f, "└─┴─┴─┘")
    }
}

impl TTTBitMap {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn is_vacant(&self, index: CellIndex3x3) -> bool {
        !self.cells.get_cell(index)
    }
    fn get_owner(&self, index: CellIndex3x3) -> Option<bool> {
        let bit = index.to_bit();
        (self.cells.0 & bit == bit).then_some(self.owner.0 & bit == bit)
    }
    pub fn get(&self, index: CellIndex3x3) -> TicTacToeStatus {
        if let Some(owner) = self.get_owner(index) {
            if owner {
                TicTacToeStatus::Second
            } else {
                TicTacToeStatus::First
            }
        } else {
            TicTacToeStatus::Vacant
        }
    }
    pub fn set_first(&mut self, index: CellIndex3x3) {
        self.cells.set_cell(index);
        // first uses 0 for ownership
    }
    pub fn set_second(&mut self, index: CellIndex3x3) {
        self.cells.set_cell(index);
        // second uses 1 for ownership
        self.owner.set_cell(index);
    }
    pub fn get_status(&self) -> TicTacToeStatus {
        for sl in MyBitMap3x3::SCORE_LINES
            .into_iter()
            .filter(|sl| *sl & self.cells == *sl)
        {
            if sl & !self.owner == sl {
                return TicTacToeStatus::First;
            }
            if sl & self.owner == sl {
                return TicTacToeStatus::Second;
            }
        }

        if self.cells == MyBitMap3x3::ONES {
            return TicTacToeStatus::Tie;
        }

        TicTacToeStatus::Vacant
    }
    pub fn iter_free(&self) -> impl Iterator<Item = CellIndex3x3> {
        CellIndex3x3::ALL_CELLS
            .into_iter()
            .filter(|i| !self.cells.get_cell(*i))
    }
    pub fn count_first_cells(&self) -> u32 {
        (self.cells & !self.owner).0.count_ones()
    }
    pub fn count_second_cells(&self) -> u32 {
        (self.cells & self.owner).0.count_ones()
    }
    pub fn count_non_vacant_cells(&self) -> u32 {
        self.cells.0.count_ones()
    }
    pub fn get_threats(&self) -> (MyBitMap3x3, MyBitMap3x3) {
        let mut first_threats = MyBitMap3x3::new();
        let mut second_threats = MyBitMap3x3::new();
        for sl in MyBitMap3x3::SCORE_LINES {
            let mask = self.cells & sl;
            if mask.0.count_ones() == 2 {
                let bit = sl & !mask;
                if mask & !self.owner == mask {
                    first_threats |= bit;
                }
                if mask & self.owner == mask {
                    second_threats |= bit;
                }
            }
        }

        (first_threats, second_threats)
    }
    pub fn get_meta_cell_threats(&self, index: CellIndex3x3) -> (u8, u8, u8, u8) {
        if !self.is_vacant(index) {
            return (0, 0, 0, 0);
        }

        let mut first_meta_threats = 0;
        let mut first_meta_small_threats = 0;
        let mut second_meta_threats = 0;
        let mut second_meta_small_threats = 0;

        for sl in MyBitMap3x3::SCORE_LINES {
            let mask = self.cells & sl;
            match mask.0.count_ones() {
                1 if mask & !self.owner == mask => {
                    first_meta_small_threats += 1;
                }
                1 if mask & self.owner == mask => {
                    second_meta_small_threats += 1;
                }
                2 if mask & !self.owner == mask => {
                    first_meta_threats += 1;
                }
                2 if mask & self.owner == mask => {
                    second_meta_threats += 1;
                }
                _ => (),
            }
        }

        (
            first_meta_threats,
            first_meta_small_threats,
            second_meta_threats,
            second_meta_small_threats,
        )
    }
    pub fn get_board_control(&self) -> (f32, f32) {
        CellIndex3x3::ALL_CELLS.into_iter().fold(
            (0.0, 0.0),
            |(mut first_control, mut second_control), index| {
                if let Some(owner) = self.get_owner(index) {
                    if owner {
                        second_control += index.cell_weight();
                    } else {
                        first_control += index.cell_weight();
                    }
                }
                (first_control, second_control)
            },
        )
    }
}
