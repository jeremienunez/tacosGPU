//! The known tokens of a prompt that a plan reads together: their rows, the row that the host
//! writes before them, and the calls that read them.
use super::sizes::word;
use super::{Choices, Draft, Part, PlanRefusal, Setting, Together, Zone};
use crate::card::Limit;
use crate::kernel::batch::Follows;
use crate::kernel::{Held, Row, Words, WORD};

/// What the kernels of a batch are given beside their rows.
pub struct Batch {
    /// The most tokens that they read together.
    pub tokens: u64,
    /// The word of the tokens of a batch.
    pub count: Row,
    /// The words of the text of each token, in their order.
    pub places: Vec<Row>,
}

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

    /// The rows of the tokens in a buffer that holds one for each, in their order: zones of as
    /// many values as `row`, which is that of the first one. They are cut together, once for all
    /// the blocks that ask for rows of this size. Each starts where every card lets a zone start,
    /// or the plan is refused by its batch.
    pub fn of_tokens(&mut self, row: Row) -> Result<Vec<Row>, PlanRefusal> {
        let (values, step) = (row.values(), Limit::OffsetAlignment.guaranteed());
        let bytes = values * WORD;
        if bytes % step != 0 {
            let takes = format!(
                "one token at a time where a row of a token has {values} values, not a multiple \
                 of {}",
                step / WORD
            );
            return Err(PlanRefusal::value(Setting::BATCH, takes));
        }
        let (first, tokens) = (self.spot(row), self.batch());
        let buffer = &mut self.buffers[first.buffer];
        // The zone of the first token stands for all of them.
        let sized = |zone: &Zone| (zone.start, zone.bytes) == (first.start, bytes);
        let cut = buffer.zones.iter().position(sized).unwrap_or_else(|| {
            let cut = buffer.zones.len();
            let zones = (0..tokens).map(|token| {
                let (name, start) =
                    (format!("{}:{token}", buffer.name), first.start + token * bytes);
                Zone { name, start, bytes }
            });
            buffer.zones.extend(zones);
            cut
        });
        let rows = (0..tokens)
            .zip(cut..)
            .map(|(_, zone)| Row::new(Held::Zone { buffer: first.buffer, zone }, values));
        Ok(rows.collect())
    }

    /// Write, after all else, how a batch is read: the row that the host writes before it, then
    /// the computations of each stage, in their order.
    pub fn lay_batch(&mut self, stages: &[Box<dyn Together>]) -> Result<(), PlanRefusal> {
        let batch = self.batch_words()?;
        let lines = word(batch.tokens);
        let lines = lines.map_err(|over| over.of("a batch", Some(Setting::BATCH)))?;
        for stage in stages {
            for computation in stage.together(self, &batch)? {
                let mut computation = computation.map(|kernel| self.call(kernel.as_ref()))?;
                if let Follows::Lines(call) = &mut computation {
                    // One line of groups for one token: a line for each of them. Only a kernel
                    // that spreads its groups over two axes takes more, and none of those by
                    // place does.
                    assert_eq!(call.groups[1], 1, "a kernel by place takes one line of groups");
                    call.groups[1] = lines;
                }
                self.work.batch.push(computation);
            }
        }
        Ok(())
    }

    /// The row that the host writes before each batch: its count, then for each token the words
    /// of a text without its tokens, which a kernel of one token reads where it reads those of
    /// the text.
    fn batch_words(&mut self) -> Result<Batch, PlanRefusal> {
        let words = self.shelf(Part::Batch, "batch", WORD)?;
        let count = self.zone(words, None, "count", &[1])?;
        let places = (0..self.batch())
            .map(|token| self.zone(words, None, &format!("place:{token}"), &[Words::TOKENS]));
        let places = places.collect::<Result<_, _>>()?;
        Ok(Batch { tokens: self.batch(), count, places })
    }
}
