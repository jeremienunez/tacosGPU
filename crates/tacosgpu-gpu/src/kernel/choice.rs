//! The next token: the highest score, and the smallest token when several have it.
use super::{along, Binding, Constant, Entry, Kernel, Row, WORD};

const FILE: &str = "choice";
const LANES: u64 = 256;
/// The scores that one group of the first choice compares.
const TOGETHER: u64 = 512;
/// A candidate: the bits of its score, then its token.
const CANDIDATE: u64 = 2;

/// The best of each 512 scores.
pub struct Shortlist {
    /// The words of the text: a score that is not finite raises the fault there.
    pub text: Row,
    /// One score for each token of the vocabulary.
    pub scores: Row,
    /// One candidate for each group.
    pub winners: Row,
}

impl Shortlist {
    /// The values that the candidates of a vocabulary take.
    pub const fn winners(vocabulary: u64) -> u64 {
        vocabulary.div_ceil(TOGETHER) * CANDIDATE
    }
}

impl Kernel for Shortlist {
    fn entry(&self) -> Entry {
        Entry { file: FILE, name: "shortlist" }
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn memory(&self) -> u64 {
        LANES * CANDIDATE * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        vec![("VOCABULARY", Constant::Count(self.scores.values()))]
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        along(self.scores.values(), TOGETHER)
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::write(0, self.text),
            Binding::read(1, self.scores),
            Binding::write(2, self.winners),
        ]
    }
}

/// The best candidate, written after the text.
pub struct Winner {
    /// The words of the text: the token goes there, and its place moves on.
    pub text: Row,
    /// The candidates.
    pub winners: Row,
}

impl Kernel for Winner {
    fn entry(&self) -> Entry {
        Entry { file: FILE, name: "winner" }
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn memory(&self) -> u64 {
        LANES * CANDIDATE * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        vec![("GROUPS", Constant::Count(self.winners.values() / CANDIDATE))]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![Binding::write(0, self.text), Binding::write(2, self.winners)]
    }
}

/// On to the next token of a prompt, which is known.
pub struct Next {
    /// The words of the text: the place moves on.
    pub text: Row,
}

impl Kernel for Next {
    fn entry(&self) -> Entry {
        Entry { file: FILE, name: "next" }
    }

    fn lanes(&self) -> u64 {
        1
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![Binding::write(0, self.text)]
    }
}
