//! A row brought to the form that the binary tables take.
use crate::kernel::{along, Binding, Entry, Kernel, Misfit, Row, Rule, WORD};

const LANES: u64 = 64;
/// The values that one lane takes, and the sums that they give.
pub(in crate::kernel) const TOGETHER: u64 = 4;
const SUMS: u64 = 8;

/// What a binary table takes of a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// Its values rounded to 8 bits, one scale for each 32, then laid by planes of bits.
    Planes,
    /// For each four of its values, their sums under every choice of signs.
    Sums,
}

/// A row brought to one of these forms.
pub struct Pack {
    /// The form.
    pub form: Form,
    /// The row.
    pub row: Row,
    /// The same row, in that form.
    pub into: Row,
    /// The words of the text: a value that is not finite raises the fault there.
    pub text: Row,
}

impl Pack {
    /// The values that share one scale.
    pub const GROUP: u64 = 32;

    /// The words that a row of `values` values takes: those of its sums, which are more than its
    /// planes. A plan keeps the same buffers in both forms.
    pub const fn words(values: u64) -> u64 {
        values / TOGETHER * SUMS
    }
}

impl Kernel for Pack {
    fn entry(&self) -> Entry {
        let name = match self.form {
            Form::Planes => "pack",
            Form::Sums => "sums",
        };
        shader!("binary/activations").entry(name)
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn memory(&self) -> u64 {
        // The largest value of each four, their bytes, the planes, then for each scale its value
        // and the sum of the steps.
        let scales = LANES * TOGETHER / Self::GROUP;
        match self.form {
            Form::Planes => (3 * LANES + 2 * scales) * WORD,
            Form::Sums => 0,
        }
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        along(self.row.values(), LANES * TOGETHER)
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![Binding::read(0, self.row), Binding::write(1, self.into), Binding::write(2, self.text)]
    }

    /// The shader has no length: it takes whole groups.
    fn check(&self) -> Result<(), Misfit> {
        let values = self.row.values();
        Rule::MultipleOf(LANES * TOGETHER).check("the values that a table takes", values)
    }
}
