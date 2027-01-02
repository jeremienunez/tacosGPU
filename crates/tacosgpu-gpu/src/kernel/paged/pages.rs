//! What the kernels of the pages share: where the keys and values are, and how many words they
//! take.
use super::{FIRST, LANES, PAGE, WORD_BITS};
use crate::kernel::{Constant, Held, Misfit, Row, Rule};
use tacosgpu_core::KvLevels;

/// A head has a multiple of so many values, and so many at most.
const WHOLE: u64 = 16;
const LONGEST: u64 = 256;

/// The shape of what a block keeps in pages, and where it keeps it.
#[derive(Debug, Clone, Copy)]
pub struct Pages {
    /// The words of the text.
    pub text: Row,
    /// The page that fills, then the first tokens, in 16 bits.
    pub open: Row,
    /// A piece of the closed pages.
    pub closed: Held,
    /// The levels of a code.
    pub levels: KvLevels,
    /// The values of one head.
    pub head: u64,
    /// The heads of queries.
    pub heads: u64,
    /// The heads of keys, which are also those of values.
    pub key_heads: u64,
    /// The places of the context.
    pub context: u64,
}

impl Pages {
    /// The counts of the row `open`: its lines, the heads of keys, the values of a head. A line
    /// is one token, its heads in 16 bits; the keys of every line come before their values.
    pub const fn open(head: u64, key_heads: u64) -> [u64; 3] {
        [PAGE + FIRST, key_heads, head]
    }

    /// The words that the keys, or the values, of one head take once their page is closed: the
    /// means and the scales of the lines in 16 bits, then the codes.
    pub const fn words(head: u64, levels: &KvLevels) -> u64 {
        head / 2 + PAGE / 2 + PAGE * head * levels.bits() as u64 / WORD_BITS
    }

    /// The counts of the sums that the lanes keep from one piece to the next: for each head and
    /// each lane, the values of the codes of one word.
    pub const fn sums(heads: u64, levels: &KvLevels) -> [u64; 3] {
        [heads, LANES, WORD_BITS / levels.bits() as u64]
    }

    /// What the shaders of the pages ask of a head.
    pub(super) fn check(&self) -> Result<(), Misfit> {
        let dimension = "the values of a head of attention";
        Rule::PowerOfTwo.check(dimension, self.head)?;
        Rule::MultipleOf(WHOLE).check(dimension, self.head)?;
        Rule::AtMost(LONGEST).check(dimension, self.head)
    }

    /// The constants of a kernel that gives or takes shares.
    pub(super) fn looked(&self) -> Vec<(&'static str, Constant)> {
        vec![
            ("HEAD", Constant::Count(self.head)),
            ("HEADS", Constant::Count(self.heads)),
            ("KEY_HEADS", Constant::Count(self.key_heads)),
            ("CONTEXT", Constant::Count(self.context)),
        ]
    }

    /// The constants of a kernel that codes a page.
    pub(super) fn coded(&self) -> Vec<(&'static str, Constant)> {
        vec![
            ("HEAD", Constant::Count(self.head)),
            ("KEY_HEADS", Constant::Count(self.key_heads)),
            self.bits(),
        ]
    }

    /// The bits of a code, as the shaders take them.
    pub(super) fn bits(&self) -> (&'static str, Constant) {
        ("BITS", Constant::Count(self.levels.bits().into()))
    }
}
