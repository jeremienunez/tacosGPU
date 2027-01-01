//! The tokens of a text, computed on a card.
use super::angles::Angles;
use super::flights::Flights;
use super::lists::Lists;
use super::steady::Steady;
use super::taken::Taken;
use super::{bytes_of, Back, BufferId, Card, Executor, Memory, Queue, Span, Trouble};
use crate::kernel::{Words, WORD};
use crate::plan::{Part, Plan};
use crate::weights::Spot;
use tacosgpu_core::Error;

/// The submissions of a prompt that are left to the card before it is waited for.
const WAITING: usize = 4;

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
        Self { card, plan, vocabulary, taken, angles, lists, flights, place: 0, left: 0, tally }
    }

    /// The plan that it follows.
    pub fn plan(&self) -> &Plan {
        &self.plan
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
        self.card.clear(&self.taken.pieces.all());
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

    /// Submit at most `most` tokens from the next place on, and say how many went: a submission
    /// stays in the piece of its first token. With a reader, each of them chooses the next one.
    fn submit(&mut self, most: u64, reader: Option<BufferId>) -> Result<usize, Trouble> {
        let (place, pieces) = (self.place, &self.taken.pieces);
        let (of, end) = ((pieces.holding(place), reader.is_some()), pieces.end(place));
        let count = most.min(self.plan.choices().steps).min(end - place);
        let list = self.lists.of(&mut self.card, (&self.plan, &self.taken), of);
        // A text is counted on 32 bits by the kernels: the plan refused a longer context.
        self.write_words(Words::END, [end as u32, place as u32]);
        if let Some(angles) = &self.angles {
            angles.send(&mut self.card, place..place + count)?;
        }
        let parts = [self.words(Words::FAULT, 1), self.words(Words::TOKENS + place + 1, count)];
        let back = reader.map(|into| Back { parts: &parts, into });
        self.card.submit(&vec![list.id; count as usize], back);
        self.place += count;
        self.tally.tokens += count;
        self.tally.calls += count * list.calls;
        self.tally.submissions += 1;
        Ok(count as usize)
    }

    /// Forget the text, and wait for what it left in flight: its tokens are nobody's.
    fn forget(&mut self) -> Result<(), Trouble> {
        self.flights.forget(&mut self.card)?;
        let text = self.taken.each(&self.plan).filter(|(buffer, _)| buffer.part.remembers());
        self.card.clear(&text.map(|(_, id)| id).collect::<Vec<_>>());
        (self.place, self.left) = (0, 0);
        self.recount();
        Ok(())
    }
}

impl<C: Card> Executor for OnCard<C> {
    fn context(&self) -> u64 {
        self.plan.choices().context
    }

    fn vocabulary(&self) -> u64 {
        self.vocabulary
    }

    fn start(
        &mut self,
        prompt: &[u32],
        most: usize,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), Trouble> {
        self.forget()?;
        self.write_words(Words::TOKENS, prompt.iter().copied());
        let known = prompt.len() as u64 - 1;
        let mut waiting = 0;
        while self.place < known {
            if waiting == WAITING {
                self.card.settle()?;
                waiting = 0;
            }
            if cancelled() {
                return Err(Error::Cancelled.into());
            }
            self.submit(known - self.place, None)?;
            waiting += 1;
        }
        self.left = most;
        Ok(())
    }

    fn next(&mut self, tokens: &mut Vec<u32>) -> Result<(), Trouble> {
        if self.flights.broken() {
            return Err(Trouble::NotFinite);
        }
        // The first token goes alone, for it is waited for. Then every reader has its own.
        let first = self.tally.chosen == 0;
        while self.left > 0 && (self.flights.is_empty() || !first) {
            let Some(reader) = self.flights.free() else { break };
            let most = if first { 1 } else { self.left as u64 };
            let place = self.place;
            let sent = self.submit(most, Some(reader))?;
            self.flights.leave(reader, place, sent);
            self.left -= sent;
            self.tally.chosen += sent as u64;
            self.tally.read_back += 1;
        }
        let chosen = self.flights.land(&mut self.card)?;
        // The tokens before the fault are right, and the text may end on one of them: the fault
        // is told when it asks for another.
        if chosen.is_empty() && self.flights.broken() {
            return Err(Trouble::NotFinite);
        }
        tokens.extend(chosen);
        Ok(())
    }
}
