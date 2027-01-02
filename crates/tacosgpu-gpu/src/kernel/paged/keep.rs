//! The keys and values of a token, into the page that fills, in 16 bits.
use super::Pages;
use crate::kernel::{Binding, Constant, Entry, Head, Kernel, Misfit, Row, WORD};

/// The keys of a token, normalized and turned as `Keys` turns them, then kept with its values in
/// the page that fills; the first tokens of a text are kept beside it too.
#[derive(Debug, Clone, Copy)]
pub struct KeepHalf {
    /// What the block keeps.
    pub pages: Pages,
    /// The keys of every head.
    pub keys: Row,
    /// One gain for each value of a head.
    pub gain: Row,
    /// The turns of each place of the submission.
    pub turns: Row,
    /// The values of every head.
    pub values: Row,
    /// The shape of a head.
    pub shape: Head,
}

impl Kernel for KeepHalf {
    fn entry(&self) -> Entry {
        shader!("positions").entry("keep_half")
    }

    fn lanes(&self) -> u64 {
        self.shape.values
    }

    /// A head to sum, and the same head once turned.
    fn memory(&self) -> u64 {
        2 * self.shape.values * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let mut constants = self.shape.constants();
        constants.push(("KEY_HEADS", Constant::Count(self.pages.key_heads)));
        constants
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.pages.key_heads, 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.pages.text),
            Binding::read(1, self.keys),
            Binding::read(2, self.gain),
            Binding::read(3, self.turns),
            Binding::read(5, self.values),
            Binding::write(7, self.pages.open),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        self.pages.check()
    }
}
