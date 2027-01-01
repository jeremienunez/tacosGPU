//! A binary table, as the kernels read it.
use crate::kernel::{Misfit, Row, Rule};

/// A binary table on the card. Its values go by blocks of 128: four words say which ones are
/// positive, and 16 bits hold their scale. The signs of every block come first, then the scales.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Table {
    /// The values that it takes.
    pub columns: u64,
    /// The values that it gives.
    pub rows: u64,
    /// Where it is.
    pub held: Row,
}

impl Table {
    /// The values of one block.
    pub const BLOCK: u64 = 128;
    /// The bytes of the signs of one block, and of its scale.
    pub const SIGNS: u64 = 16;
    /// The bytes of its scale.
    pub const SCALE: u64 = 2;
    /// The bytes of one block.
    pub const BYTES: u64 = Self::SIGNS + Self::SCALE;
    /// The kernels read four words at once: a table that ended short of four would lose its
    /// last scales.
    pub const READ: u64 = 16;

    /// Whether its rows are made of whole blocks.
    pub fn check(&self) -> Result<(), Misfit> {
        Rule::MultipleOf(Self::BLOCK).check("the columns of a table", self.columns)
    }
}
