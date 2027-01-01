//! A ternary table, as the kernels read it.
use super::{Misfit, Row, Rule};

/// A ternary table on the card. Its values go by blocks of 128: four words say which ones are
/// positive, four which ones are negative, and 16 bits hold their scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Table {
    /// The values that it takes.
    pub columns: u64,
    /// The values that it gives.
    pub rows: u64,
    /// Two planes of signs.
    pub signs: Row,
    /// One scale for each block.
    pub scales: Row,
}

impl Table {
    /// The values of one block.
    pub const BLOCK: u64 = 128;
    /// The bytes of the signs of one block.
    pub const SIGNS: u64 = 32;
    /// The bytes of the scale of one block.
    pub const SCALE: u64 = 2;

    /// Whether its rows are made of whole blocks.
    pub fn check(&self) -> Result<(), Misfit> {
        Rule::MultipleOf(Self::BLOCK).check("the columns of a table", self.columns)
    }
}
