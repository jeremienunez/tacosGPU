//! A row turned by the normalized Walsh-Hadamard matrix, block by block.
use super::{inverse_root, Binding, Constant, Entry, Kernel, Misfit, Row, Rule, WORD};

const LANES: u64 = 256;

/// Which way a row goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// The signs, then the matrix: what a ternary table receives.
    Fold,
    /// The matrix, then the signs: the row of a token, back to the plain basis.
    Unfold,
}

/// A row turned one way or the other.
pub struct Turn {
    /// Which way.
    pub way: Way,
    /// The row to turn.
    pub row: Row,
    /// One or minus one for each value.
    pub signs: Row,
    /// The row once turned.
    pub into: Row,
    /// The values that the matrix turns together.
    pub block: u64,
}

impl Kernel for Turn {
    fn entry(&self) -> Entry {
        let name = match self.way {
            Way::Fold => "fold",
            Way::Unfold => "unfold",
        };
        Entry { file: "rotation", name }
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn memory(&self) -> u64 {
        self.block * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let scale = inverse_root(self.block);
        vec![("FOLD", Constant::Count(self.block)), ("SCALE", Constant::Float(scale))]
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.row.values() / self.block, 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![Binding::read(0, self.row), Binding::read(1, self.signs), Binding::write(2, self.into)]
    }

    fn check(&self) -> Result<(), Misfit> {
        Rule::PowerOfTwo.check("the values that a rotation turns together", self.block)?;
        Rule::MultipleOf(self.block).check("the values of a rotated row", self.row.values())
    }
}
