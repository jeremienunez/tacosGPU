//! A model on a card. `text` runs the tokens of a text there.
use super::angles::Angles;
use super::flights::Flights;
use super::lists::Lists;
use super::steady::Steady;
use super::taken::Taken;
use super::{bytes_of, Card, Executor, Memory, Span, Trouble};
use crate::kernel::WORD;
use crate::plan::{Part, Plan};
use crate::weights::Spot;

mod batch;
mod text;

/// What a text asked of the card.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// The tokens that went through the model.
    pub tokens: u64,
    /// Those whose scores chose the next one.
    pub chosen: u64,
    /// The calls of the kernels.
    pub calls: u64,
    /// The submissions.
    pub submissions: u64,
    /// The submissions that read several tokens together.
    pub batches: u64,
    /// The submissions that were read back.
    pub read_back: u64,
}

/// A model that is whole on a card.
pub struct OnCard<C> {
    card: Steady<C>,
    plan: Plan,
    vocabulary: u64,
    taken: Taken,
    angles: Option<Angles>,
    lists: Lists,
    flights: Flights,
    /// The next place to compute.
    place: u64,
    /// The tokens that are still to be chosen.
    left: usize,
    /// Why the card has no place for the next token. The text stops there.
    full: Option<Trouble>,
    tally: Tally,
}

impl<C: Card> OnCard<C> {
    /// A model whose buffers were taken.
    pub(super) fn new(
        card: Steady<C>,
        (plan, vocabulary): (Plan, u64),
        taken: Taken,
        angles: Option<Angles>,
    ) -> Self {
        let readers = taken.each(&plan).filter(|(buffer, _)| buffer.part == Part::Readers);
        let flights = Flights::new(readers.map(|(_, id)| id).collect());
        let (lists, tally) = (Lists::default(), Tally::default());
        let (place, left, full) = (0, 0, None);
        Self { card, plan, vocabulary, taken, angles, lists, flights, place, left, full, tally }
    }

    /// The plan that it follows.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The bytes that the card holds for the model now: the keys and values follow the text.
    pub fn bytes(&self) -> u64 {
        // A plan whose bytes cannot be counted was refused.
        self.plan.fixed().unwrap_or(u64::MAX).saturating_add(self.taken.pieces.held())
    }

    /// What was asked of the card since the text started, or since `recount`.
    pub fn tally(&self) -> Tally {
        self.tally
    }

    /// Count from nothing again. A request may be refused before its text starts: what the text
    /// before asked of the card is not its own.
    pub fn recount(&mut self) {
        self.tally = Tally::default();
    }

    /// Write weights.
    pub(super) fn fill(&mut self, spot: Spot, bytes: &[u8]) {
        self.card.write(self.taken.buffer(spot.buffer), spot.start, bytes);
    }

    /// Wait until everything asked so far is done.
    pub(super) fn settle(&mut self) -> Result<(), Trouble> {
        Ok(self.card.settle()?)
    }

    /// Write every buffer of a text once, and compute one token for nothing.
    pub(super) fn warm_up(&mut self) -> Result<(), Trouble> {
        let mut cleared = self.taken.pieces.all();
        // One token reaches only the first row of what a batch fills, and a card may grant
        // memory that it does not have.
        if self.plan.batch() > 1 {
            let filled = |part| matches!(part, Part::Batch | Part::Working);
            let rows = self.taken.each(&self.plan).filter(|(buffer, _)| filled(buffer.part));
            cleared.extend(rows.map(|(_, id)| id));
        }
        self.card.clear(&cleared);
        self.start(&[0], 1, &|| false)?;
        self.next(&mut Vec::new())?;
        self.recount();
        Ok(())
    }

    /// Where `count` words of the text are, from the one that `Words` numbers `first`.
    fn words(&self, first: u64, count: u64) -> Span {
        let text = self.plan.words().expect("a model on a card keeps its text there");
        let start = text.after(first * WORD).start;
        Span { buffer: self.taken.buffer(text.buffer), start, bytes: count * WORD }
    }

    fn write_words(&mut self, first: u64, words: impl IntoIterator<Item = u32>) {
        let Span { buffer, start, .. } = self.words(first, 0);
        self.card.write(buffer, start, &bytes_of(words));
    }
}
