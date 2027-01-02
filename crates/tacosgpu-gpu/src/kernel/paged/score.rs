//! The scores of a head against the keys of a text that is kept in pages.
use super::{levels, Pages, LANES, PLAN};
use crate::kernel::{Binding, Constant, Entry, Kernel, Misfit, Row, WORD};

/// The scores of the closed pages of one piece. It runs on each piece that holds the text, in
/// their order.
#[derive(Debug, Clone, Copy)]
pub struct ScorePages {
    /// What the block keeps, and the piece that is scored.
    pub pages: Pages,
    /// The queries of every head.
    pub query: Row,
    /// The same queries, mixed as the keys were before they were coded.
    pub folded: Row,
    /// One share for each place of the context and each head.
    pub shares: Row,
    /// What a score is multiplied by.
    pub scale: f32,
}

/// The scores of the page that fills, and those of the first tokens.
#[derive(Debug, Clone, Copy)]
pub struct ScoreOpen {
    /// What the block keeps.
    pub pages: Pages,
    /// The queries of every head.
    pub query: Row,
    /// One share for each place of the context and each head.
    pub shares: Row,
    /// What a score is multiplied by.
    pub scale: f32,
}

impl Kernel for ScorePages {
    fn entry(&self) -> Entry {
        shader!("paged/closed").entry("score_pages")
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn memory(&self) -> u64 {
        (PLAN + LANES) * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let mut constants = self.pages.looked();
        constants.push(("SCALE", Constant::Float(self.scale)));
        constants.push(self.pages.bits());
        constants.extend(levels::sizes(&self.pages.levels));
        constants
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.pages.heads, 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.pages.text),
            Binding::read(1, self.query),
            Binding::read(2, self.folded),
            Binding::read(3, self.pages.closed),
            Binding::write(4, self.shares),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        self.pages.check()
    }
}

impl Kernel for ScoreOpen {
    fn entry(&self) -> Entry {
        shader!("paged/open").entry("score_open")
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let mut constants = self.pages.looked();
        constants.push(("SCALE", Constant::Float(self.scale)));
        constants
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.pages.heads, 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.pages.text),
            Binding::read(1, self.query),
            Binding::read(2, self.pages.open),
            Binding::write(3, self.shares),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        self.pages.check()
    }
}
