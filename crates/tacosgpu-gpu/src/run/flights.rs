//! The submissions whose tokens the host did not read yet.
use super::{BufferId, CardFault, Queue};
use std::collections::VecDeque;

/// A submission on its way: where its tokens come back, the place that chose the first of them,
/// and how many they are.
#[derive(Debug, Clone, Copy)]
struct Flight {
    reader: BufferId,
    place: u64,
    tokens: usize,
}

/// The submissions in flight, the oldest first. Each of them has a reader of its own.
#[derive(Debug)]
pub struct Flights {
    readers: Vec<BufferId>,
    out: VecDeque<Flight>,
    /// Whether a place of the text has no finite values. No token after it is given.
    broken: bool,
}

impl Flights {
    /// No submission yet.
    pub fn new(readers: Vec<BufferId>) -> Self {
        Self { readers, out: VecDeque::new(), broken: false }
    }

    /// Whether no submission is in flight.
    pub fn is_empty(&self) -> bool {
        self.out.is_empty()
    }

    /// A reader that no submission fills.
    pub fn free(&self) -> Option<BufferId> {
        let taken = |reader: &BufferId| self.out.iter().any(|flight| flight.reader == *reader);
        self.readers.iter().copied().find(|reader| !taken(reader))
    }

    /// A submission left, and brings back in `reader` the `tokens` tokens that the places from
    /// `place` on choose.
    pub fn leave(&mut self, reader: BufferId, place: u64, tokens: usize) {
        self.out.push_back(Flight { reader, place, tokens });
    }

    /// Whether the text met a place that has no finite values, among the submissions that
    /// landed.
    pub fn broken(&self) -> bool {
        self.broken
    }

    /// Wait for the oldest one, and give its tokens: those that were chosen before the fault of
    /// the text, when it has one.
    pub fn land(&mut self, card: &mut impl Queue) -> Result<Vec<u32>, CardFault> {
        let Some(Flight { reader, place, tokens }) = self.out.pop_front() else {
            return Ok(Vec::new());
        };
        let mut words = vec![0; 1 + tokens];
        card.read(reader, &mut words)?;
        let fault = u64::from(words.remove(0));
        // The fault is a place plus one, and the text may have met it before this submission.
        if let Some(broken) = fault.checked_sub(1) {
            self.broken = true;
            words.truncate(broken.saturating_sub(place) as usize);
        }
        Ok(words)
    }

    /// Wait for all of them, whose tokens are nobody's: another text comes, without a fault.
    pub fn forget(&mut self, card: &mut impl Queue) -> Result<(), CardFault> {
        while !self.is_empty() {
            self.land(card)?;
        }
        self.broken = false;
        Ok(())
    }
}
