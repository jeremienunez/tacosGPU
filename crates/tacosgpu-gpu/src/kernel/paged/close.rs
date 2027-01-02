//! A page that just filled, coded: the means of its numbers, then the codes and the scales of its
//! lines.
use super::{levels, Pages, HELD, LANES, PAGE, VECTOR};
use crate::kernel::{inverse_root, Binding, Constant, Entry, Kernel, Misfit, Row, WORD};

/// The mean of each number of each head over the page, written in the piece.
#[derive(Debug, Clone, Copy)]
pub struct PageMean {
    /// What the block keeps, and the piece that receives the page.
    pub pages: Pages,
}

/// The codes and the scales of the lines of the page, from the means that `PageMean` wrote.
#[derive(Debug, Clone, Copy)]
pub struct ClosePage {
    /// What the block keeps, and the piece that receives the page.
    pub pages: Pages,
    /// One or minus one for each value of a head: those of the mix.
    pub signs: Row,
}

impl Kernel for PageMean {
    fn entry(&self) -> Entry {
        shader!("paged/close").entry("page_mean")
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        self.pages.coded()
    }

    /// One group for each head of keys, then of values.
    fn groups(&self, _: u64) -> [u64; 2] {
        [2 * self.pages.key_heads, 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.pages.text),
            Binding::read(1, self.pages.open),
            Binding::write(3, self.pages.closed),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        self.pages.check()
    }
}

impl Kernel for ClosePage {
    fn entry(&self) -> Entry {
        shader!("paged/close").entry("page_close")
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn memory(&self) -> u64 {
        (HELD + LANES * VECTOR) * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let mut constants = self.pages.coded();
        constants.push(("SCALE", Constant::Float(inverse_root(self.pages.head))));
        constants.extend(levels::sizes(&self.pages.levels));
        constants.extend(levels::cuts(&self.pages.levels));
        constants
    }

    /// One group for each pair of lines, whose scales share a word, and each head.
    fn groups(&self, _: u64) -> [u64; 2] {
        [PAGE / 2, 2 * self.pages.key_heads]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.pages.text),
            Binding::read(1, self.pages.open),
            Binding::read(2, self.signs),
            Binding::write(3, self.pages.closed),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        self.pages.check()
    }
}
