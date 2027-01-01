//! The submissions whose tokens the host did not read yet.
use super::{BufferId, CardFault, Queue};
use std::collections::VecDeque;

/// A submission on its way: where its tokens come back, and how many they are.
#[derive(Debug, Clone, Copy)]
struct Flight {
    reader: BufferId,
    tokens: usize,
}

/// The submissions in flight, the oldest first. Each of them has a reader of its own.
#[derive(Debug)]
pub struct Flights {
    readers: Vec<BufferId>,
    out: VecDeque<Flight>,
}

impl Flights {
    /// No submission yet.
    pub fn new(readers: Vec<BufferId>) -> Self {
        Self { readers, out: VecDeque::new() }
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

    /// A submission left, and brings back `tokens` tokens in `reader`.
    pub fn leave(&mut self, reader: BufferId, tokens: usize) {
        self.out.push_back(Flight { reader, tokens });
    }

    /// Wait for the oldest one, and give its words: the fault of the text, then its tokens.
    pub fn land(&mut self, card: &mut impl Queue) -> Result<Vec<u32>, CardFault> {
        let Some(Flight { reader, tokens }) = self.out.pop_front() else {
            return Ok(Vec::new());
        };
        let mut words = vec![0; 1 + tokens];
        card.read(reader, &mut words)?;
        Ok(words)
    }
}
