//! The known tokens of a prompt that a plan reads together: their rows, and the row that the
//! host writes before them.
use super::{Choices, Draft, Part, PlanRefusal};
use crate::kernel::{Row, Words, WORD};

/// The most that a plan of these choices reads together: the batch that was asked, no longer
/// than a submission, and one token without it.
pub(super) fn held(choices: &Choices) -> u64 {
    choices.batch.map_or(1, |batch| batch.min(choices.steps).max(1))
}

impl Draft {
    /// A row that the stages share by its name, once for each token of a batch: as many values
    /// as the product of `counts` for each. Gives that of the first token.
    pub fn per_token(
        &mut self,
        name: impl Into<String>,
        counts: &[u64],
    ) -> Result<Row, PlanRefusal> {
        let all: Vec<u64> = [self.batch()].into_iter().chain(counts.iter().copied()).collect();
        let row = self.shared(Part::Working, name, &all)?;
        let at = self.spot(row).buffer;
        if !self.grown.contains(&at) {
            self.grown.push(at);
        }
        Ok(row.first(row.values() / self.batch()))
    }

    /// The row that the host writes before each batch: its count, then for each token the words
    /// of a text without its tokens, which a kernel of one token reads where it reads those of
    /// the text.
    pub fn lay_batch(&mut self) -> Result<(), PlanRefusal> {
        let words = self.shelf(Part::Batch, "batch", WORD)?;
        self.zone(words, None, "count", &[1])?;
        for token in 0..self.batch() {
            self.zone(words, None, &format!("place:{token}"), &[Words::TOKENS])?;
        }
        Ok(())
    }
}
