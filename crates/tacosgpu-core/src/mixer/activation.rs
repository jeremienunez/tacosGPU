//! The rule under which a rotated table receives its row.
use crate::operators::{fold_f32, int8_round_f32, SignRow};
use crate::Error;

/// How the row that a rotated table receives is written: the activation rules
/// of docs/HYBRID.md. A model is held to the record of the rule that it runs
/// under, never to the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activation {
    /// As it is turned: 32-bit floats.
    Float,
    /// Turned, then rounded to 8 bits by consecutive groups of `group` values.
    Int8 {
        /// The values of a group: it divides every width that a table reads.
        group: usize,
    },
}

impl Activation {
    /// Give `row` the form in which a rotated table receives it: its signs,
    /// the turn by groups of `block` values, then the rounding of the rule.
    ///
    /// The refusals are those of `fold_f32`, then of `int8_round_f32`: a row
    /// that is refused by the second is already turned, discard it.
    pub fn receive(
        &self,
        row: &mut [f32],
        signs: Option<SignRow<'_>>,
        block: usize,
    ) -> Result<(), Error> {
        fold_f32(row, signs, block)?;
        match *self {
            Self::Float => Ok(()),
            Self::Int8 { group } => int8_round_f32(row, group),
        }
    }
}
