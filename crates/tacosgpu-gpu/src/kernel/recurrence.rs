//! The memory of a recurrent block.
use super::{inverse_root, Binding, Constant, Entry, Kernel, Misfit, Row, Rule, WORD};

/// What the lanes share: the query and the key of a head, as they are and while they are summed.
const SHARED: u64 = 4;

/// One step of the memory: a square for each value head, corrected towards the token, then
/// read with its query.
pub struct Recurrence {
    /// The queries of every key head, their keys, then the values of every value head.
    pub projected: Row,
    /// The two shares of each head.
    pub rates: Row,
    /// The squares.
    pub memory: Row,
    /// What each head reads there.
    pub into: Row,
    /// The values of one head, and the side of its square.
    pub state: u64,
    /// The heads of queries, which are also those of keys.
    pub key_heads: u64,
    /// The length that no query and no key is counted under.
    pub epsilon: f32,
}

/// The values of one head of a recurrent block: a group has one lane for each, and sums them
/// by halves.
pub fn check_state(state: u64) -> Result<(), Misfit> {
    Rule::PowerOfTwo.check("the values of a head of a recurrent block", state)
}

impl Kernel for Recurrence {
    fn entry(&self) -> Entry {
        shader!("recurrence").entry("recurrence")
    }

    fn lanes(&self) -> u64 {
        self.state
    }

    fn memory(&self) -> u64 {
        SHARED * self.state * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        vec![
            ("STATE", Constant::Count(self.state)),
            ("KEY_HEADS", Constant::Count(self.key_heads)),
            ("SCALE", Constant::Float(inverse_root(self.state))),
            ("EPSILON", Constant::Float(self.epsilon)),
        ]
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.into.values() / self.state, 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.projected),
            Binding::read(1, self.rates),
            Binding::write(2, self.memory),
            Binding::write(3, self.into),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        check_state(self.state)
    }
}
