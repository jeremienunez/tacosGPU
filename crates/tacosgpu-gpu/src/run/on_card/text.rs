//! The tokens of a text, computed on a card.
use super::OnCard;
use crate::kernel::Words;
use crate::run::lists::Sort;
use crate::run::{Back, BufferId, Card, Executor, Memory, Queue, Trouble};
use tacosgpu_core::Error;

/// The submissions of a prompt that are left to the card before it is waited for.
const WAITING: usize = 4;

impl<C: Card> OnCard<C> {
    /// Submit at most `most` tokens from the next place on, and say how many went: a submission
    /// stays in the piece of its first token. With a reader, each of them chooses the next one.
    /// Without one they are known, and the plan may have several of them read together. A batch
    /// stays in the page of its first token, and each page that fills is closed at once.
    fn submit(&mut self, most: u64, reader: Option<BufferId>) -> Result<usize, Trouble> {
        let (place, pieces) = (self.place, &self.taken.pieces);
        let end = pieces.end(place);
        let count = most.min(self.plan.choices().steps).min(end - place);
        let page = self.plan.page();
        // Known tokens go together, as many as a batch takes. One alone goes as a token.
        let (count, sort) = if reader.is_none() && self.plan.batch() > 1 {
            let most = count.min(self.plan.batch());
            let most = page.map_or(most, |page| most.min(page - place % page));
            match most {
                2.. => (most, Sort::Batch { tokens: most }),
                _ => (most, Sort::Token { chosen: false }),
            }
        } else {
            (count, Sort::Token { chosen: reader.is_some() })
        };
        let list = self.lists.of(&mut self.card, (&self.plan, &self.taken), (end, sort));
        // The list that closes a page is made only for a submission that fills one.
        let closes = |after: u64| page.is_some_and(|page| after % page == 0);
        let closing = (place + 1..=place + count).any(closes).then(|| {
            self.lists.of(&mut self.card, (&self.plan, &self.taken), (end, Sort::Closing))
        });
        // A text is counted on 32 bits by the kernels: the plan refused a longer context.
        self.write_words(Words::END, [end as u32, place as u32]);
        if let Some(angles) = &self.angles {
            angles.send(&mut self.card, place..place + count)?;
        }
        // A token runs its list once; a batch runs one list for all its tokens. `ends` has the
        // place after each of these runs.
        let ends = match sort {
            Sort::Batch { .. } => {
                self.write_batch(place..place + count, end);
                self.tally.batches += 1;
                place + count..place + count + 1
            }
            _ => place + 1..place + count + 1,
        };
        let mut runs = Vec::new();
        for after in ends {
            runs.push(list);
            runs.extend(closing.filter(|_| closes(after)));
        }
        let parts = [self.words(Words::FAULT, 1), self.words(Words::TOKENS + place + 1, count)];
        let back = reader.map(|into| Back { parts: &parts, into });
        self.card.submit(&runs.iter().map(|run| run.id).collect::<Vec<_>>(), back);
        self.place += count;
        self.tally.tokens += count;
        self.tally.calls += runs.iter().map(|run| run.calls).sum::<u64>();
        self.tally.submissions += 1;
        Ok(count as usize)
    }

    /// Forget the text, and wait for what it left in flight: its tokens are nobody's.
    fn forget(&mut self) -> Result<(), Trouble> {
        self.flights.forget(&mut self.card)?;
        let text = self.taken.each(&self.plan).filter(|(buffer, _)| buffer.part.remembers());
        self.card.clear(&text.map(|(_, id)| id).collect::<Vec<_>>());
        (self.place, self.left, self.full) = (0, 0, None);
        self.recount();
        Ok(())
    }

    /// Ask the card for `asked` places, or for as many as it has room for. Refused when it has
    /// not those of a text of `text` tokens.
    fn reach(&mut self, text: u64, asked: u64) -> Result<(), Trouble> {
        self.lists.forget(&mut self.card);
        self.taken.pieces.reach(&mut self.card, &self.plan, text, asked)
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
        let text = prompt.len() as u64;
        if self.taken.pieces.room() < text {
            self.reach(text, self.plan.places().least(text))?;
        }
        self.write_words(Words::TOKENS, prompt.iter().copied());
        let known = text - 1;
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
        while self.left > 0 && self.full.is_none() && (self.flights.is_empty() || !first) {
            let Some(reader) = self.flights.free() else { break };
            let most = if first { 1 } else { self.left as u64 };
            // More places come before they are missed: no submission is cut for them, unless the
            // card has none to give.
            let text = self.place + most.min(self.plan.choices().steps);
            let (text, room) = (text.min(self.context()), self.taken.pieces.room());
            if room < text {
                self.full = self.reach(self.place + 1, self.plan.places().after(room, text)).err();
            }
            if self.full.is_some() {
                break;
            }
            let place = self.place;
            let sent = self.submit(most, Some(reader))?;
            self.flights.leave(reader, place, sent);
            self.left -= sent;
            self.tally.chosen += sent as u64;
            self.tally.read_back += 1;
        }
        // The tokens that the card chose before it was full are given first.
        if let Some(full) = self.full.as_ref().filter(|_| self.flights.is_empty()) {
            return Err(full.clone());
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
