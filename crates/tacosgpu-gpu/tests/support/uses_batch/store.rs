//! What each word of each buffer holds while a list of calls is followed.
use std::collections::{BTreeMap, HashMap};

/// A buffer of a plan, or a piece of the keys and values of a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum At {
    Buffer(usize),
    Piece { block: usize, piece: usize },
}

/// What is kept where a binding looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Weights,
    /// What a recurrent block remembers, from one token to the next.
    Memory,
    /// Keys and values, `each` words to a place, from the place `first` of the text.
    Kept {
        first: u64,
        each: u64,
    },
    Shares,
    /// A row of a token, or what the host writes.
    Row,
}

/// What a binding is given: `bytes` bytes from the byte `start` on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bound {
    pub at: At,
    pub start: u64,
    pub bytes: u64,
    pub kind: Kind,
}

impl Bound {
    pub fn words(&self) -> u64 {
        self.bytes.div_ceil(4)
    }
}

/// What one word holds. Places are those of the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    /// The word of the place, of the fault, of the end of the piece, of the start of the
    /// submission, and the tokens of a batch.
    Place(u64),
    Fault,
    End(u64),
    Start(u64),
    Count(u64),
    /// The id of a place: the word `base` holds the one of place 0.
    Ids {
        base: u64,
    },
    /// The angles of the places from `first` on, `each` words to a place, from the word `base`.
    Angles {
        base: u64,
        each: u64,
        first: u64,
    },
    /// Keys and values that the text left, laid the same way.
    Kept {
        base: u64,
        each: u64,
        first: u64,
    },
    /// A memory as the text left it.
    Memory,
    /// Where a head of attention stands among the pieces: the place that it takes next.
    Stands {
        next: u64,
        closed: bool,
        place: u64,
        by: usize,
    },
    /// Written for the token at `place`, by the call of rank `by` among those of that token.
    Made {
        place: u64,
        by: usize,
    },
}

/// Ranges of words that do not overlap, by their first word: each with its end and its tag.
#[derive(Debug, Default)]
struct Words(BTreeMap<u64, (u64, Tag)>);

impl Words {
    fn write(&mut self, from: u64, to: u64, tag: Tag) {
        if let Some((&start, &(end, old))) = self.0.range(..from).next_back() {
            if end > from {
                self.0.insert(start, (from, old));
                if end > to {
                    self.0.insert(to, (end, old));
                }
            }
        }
        let inside: Vec<u64> = self.0.range(from..to).map(|(&start, _)| start).collect();
        for start in inside {
            let (end, old) = self.0.remove(&start).expect("its range");
            if end > to {
                self.0.insert(to, (end, old));
            }
        }
        self.0.insert(from, (to, tag));
    }

    fn read(&self, from: u64, to: u64) -> Vec<(u64, u64, Option<Tag>)> {
        let before = self.0.range(..from).next_back().filter(|(_, &(end, _))| end > from);
        let (mut found, mut at) = (Vec::new(), from);
        for (&start, &(end, tag)) in before.into_iter().chain(self.0.range(from..to)) {
            if start > at {
                found.push((at, start, None));
            }
            let (low, high) = (start.max(from), end.min(to));
            found.push((low, high, Some(tag)));
            at = high;
        }
        if at < to {
            found.push((at, to, None));
        }
        found
    }
}

/// Every buffer, word by word. The indices are those of the words of a binding.
#[derive(Debug, Default)]
pub struct Store(HashMap<At, Words>);

impl Store {
    pub fn write(&mut self, bound: Bound, from: u64, words: u64, tag: Tag) {
        let from = bound.start / 4 + from;
        if words > 0 {
            self.0.entry(bound.at).or_default().write(from, from + words, tag);
        }
    }

    /// The parts of these words, by the words of the buffer, each with what it holds.
    pub fn read(&self, bound: Bound, from: u64, words: u64) -> Vec<(u64, u64, Option<Tag>)> {
        let from = bound.start / 4 + from;
        match self.0.get(&bound.at) {
            Some(held) => held.read(from, from + words),
            None => vec![(from, from + words, None)],
        }
    }

    pub fn word(&self, bound: Bound, index: u64) -> Option<Tag> {
        self.read(bound, index, 1)[0].2
    }

    /// The first byte of the buffer that holds something written for the token at `place`.
    pub fn first_of(&self, at: At, place: u64) -> Option<u64> {
        let own = |tag: &Tag| matches!(tag, Tag::Made { place: other, .. } if *other == place);
        let found = self.0.get(&at)?.0.iter().find(|(_, (_, tag))| own(tag));
        found.map(|(&start, _)| start * 4)
    }
}
