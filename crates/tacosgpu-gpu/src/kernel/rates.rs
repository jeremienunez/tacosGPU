//! How much of its memory a recurrent block keeps, and how much it writes there.
use super::{Binding, Constant, Entry, Kernel, Misfit, Row, Rule, WORD};

const LANES: u64 = 64;
/// What a head receives: the share that is kept, then the share that is written.
const SHARES: u64 = 2;
/// The values of the row that a lane reads at once.
const TOGETHER: u64 = 4;

/// The two shares of each head, from the row of the token.
pub struct Rates {
    /// The row of the token.
    pub row: Row,
    /// For each head, a row that says how much is kept.
    pub keep: Row,
    /// For each head, a row that says how much is written.
    pub write: Row,
    /// The speed of each head.
    pub speed: Row,
    /// What each head adds before its speed.
    pub shift: Row,
    /// The two shares of each head.
    pub into: Row,
}

impl Rates {
    /// The values that `heads` heads receive.
    pub const fn values(heads: u64) -> u64 {
        SHARES * heads
    }
}

impl Kernel for Rates {
    fn entry(&self) -> Entry {
        shader!("rates").entry("rates")
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn memory(&self) -> u64 {
        LANES * SHARES * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        vec![("WIDTH", Constant::Count(self.row.values()))]
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.into.values() / SHARES, 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.row),
            Binding::read(1, self.keep),
            Binding::read(2, self.write),
            Binding::read(3, self.speed),
            Binding::read(4, self.shift),
            Binding::write(5, self.into),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        Rule::MultipleOf(TOGETHER).check("the width of the model", self.row.values())
    }
}
