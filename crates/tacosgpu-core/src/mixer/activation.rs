//! The rule under which a rotated table receives its row.
use crate::operators::{fold_f32, int8_round_f32, SignRow};
use crate::{Error, HybridConfiguration};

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
    /// Whether the tables of the model of `configuration` take their rows
    /// under this rule: the answer that a session gives when it starts, known
    /// from the directory alone, before any weight is read.
    ///
    /// `Float` fits every model. The groups of `Int8` must divide the four
    /// widths that a table of the model reads: the state, the inside of the
    /// feed-forward part, the queries of the attention and the inside of the
    /// recurrent part. A group of zero, or one that leaves a remainder in any
    /// of them, is refused (`InvalidShape`).
    pub fn fits(&self, configuration: &HybridConfiguration<'_>) -> Result<(), Error> {
        let Self::Int8 { group } = *self else {
            return Ok(());
        };
        let (shape, memory) = (configuration.shape(), configuration.recurrent());
        let query = configuration.attention().query_len();
        let received = [shape.embedding(), shape.feed_forward(), query, memory.inner_len()];
        if group == 0 || received.iter().any(|width| width % group != 0) {
            return Err(Error::InvalidShape);
        }
        Ok(())
    }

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
