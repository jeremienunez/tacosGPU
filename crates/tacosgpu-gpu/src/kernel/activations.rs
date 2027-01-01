//! Activations rounded to 8 bits: what a ternary table receives.
use super::{along, Binding, Constant, Entry, Kernel, Misfit, Row, Rule, Table};

const LANES: u64 = 16;

/// A row rounded to 8 bits, one scale for each 32 values, then laid by planes of bits.
pub struct Pack {
    /// The row to round.
    pub row: Row,
    /// Its planes, its signs and its scales.
    pub into: Row,
    /// The words of the text: a value that is not finite raises the fault there.
    pub text: Row,
}

impl Pack {
    /// The values that share one scale.
    pub const GROUP: u64 = 32;
    /// The words of a block of 128 values: seven planes, the signs, the scales.
    const PACKED: u64 = 36;

    /// The words that a row of `values` values takes once packed.
    pub const fn words(values: u64) -> u64 {
        values / Table::BLOCK * Self::PACKED
    }
}

impl Kernel for Pack {
    fn entry(&self) -> Entry {
        Entry { file: "activations", name: "pack" }
    }

    fn name(&self) -> String {
        format!("pack:{}", self.row.values())
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        vec![("VALUES", Constant::Count(self.row.values()))]
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        along(self.row.values(), LANES * Self::GROUP)
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![Binding::read(0, self.row), Binding::write(1, self.into), Binding::write(2, self.text)]
    }

    fn check(&self) -> Result<(), Misfit> {
        Rule::MultipleOf(Table::BLOCK).check("the values that a table takes", self.row.values())
    }
}
