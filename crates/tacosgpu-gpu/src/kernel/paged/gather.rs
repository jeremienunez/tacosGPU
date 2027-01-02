//! What a head takes from the tokens of a text that is kept in pages.
use super::{levels, Pages, LANES, PLAN, SHARED, VECTOR};
use crate::kernel::{Binding, Constant, Entry, Kernel, Misfit, Row, WORD};

/// What the values of the closed pages of one piece give, by their shares. It runs on each piece
/// that holds the text, in their order; the sums go from one piece to the next.
#[derive(Debug, Clone, Copy)]
pub struct GatherPages {
    /// What the block keeps, and the piece that is read.
    pub pages: Pages,
    /// One share for each place of the context and each head.
    pub shares: Row,
    /// The sums of the lanes, of the counts of `Pages::sums`.
    pub sums: Row,
    /// The means of the pages, each by the shares of its page: one for each value of a head.
    pub means: Row,
    /// What each head takes from the codes, in the basis of the mix.
    pub gathered: Row,
}

/// What the first tokens and the page that fills give, added to what the closed pages gave, then
/// the gates.
#[derive(Debug, Clone, Copy)]
pub struct LeaveOpen {
    /// What the block keeps.
    pub pages: Pages,
    /// For each head its queries, then its gates.
    pub projected: Row,
    /// One share for each place of the context and each head.
    pub shares: Row,
    /// `gathered`, back in the plain basis.
    pub unfolded: Row,
    /// The means of the pages, by their shares.
    pub means: Row,
    /// What each head takes.
    pub into: Row,
}

impl Kernel for GatherPages {
    fn entry(&self) -> Entry {
        shader!("paged/closed").entry("gather_pages")
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn memory(&self) -> u64 {
        (PLAN + LANES + SHARED * VECTOR) * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let mut constants = self.pages.looked();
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
            Binding::read(3, self.pages.closed),
            Binding::write(4, self.shares),
            Binding::write(5, self.sums),
            Binding::write(6, self.means),
            Binding::write(7, self.gathered),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        self.pages.check()
    }
}

impl Kernel for LeaveOpen {
    fn entry(&self) -> Entry {
        shader!("paged/open").entry("leave_open")
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        self.pages.looked()
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.pages.heads, 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.pages.text),
            Binding::read(2, self.pages.open),
            Binding::write(3, self.shares),
            Binding::read(4, self.projected),
            Binding::read(5, self.unfolded),
            Binding::read(6, self.means),
            Binding::write(7, self.into),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        self.pages.check()
    }
}
