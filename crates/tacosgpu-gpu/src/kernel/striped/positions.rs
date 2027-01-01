//! The queries and the keys of an attention, turned to the position of their token.
use super::Heads;
use crate::kernel::{Binding, Constant, Entry, Held, Kernel, Misfit, Row, Rule, WORD};

/// A lane takes two values of a head, one in each half.
const LANES: u64 = 64;
const PAIR: u64 = 2;

/// The queries and the keys of a token, each head normalized then turned. The keys are kept
/// with the values of the token.
#[derive(Debug, Clone, Copy)]
pub struct Positions {
    /// The words of the text: where the token is, and where its piece ends.
    pub text: Row,
    /// The queries of every head, its keys, then its values. The queries are turned in place.
    pub projected: Row,
    /// One gain for each value of a head of queries.
    pub query_gain: Row,
    /// The same for a head of keys.
    pub key_gain: Row,
    /// The turns of each place of the context.
    pub turns: Row,
    /// The piece of the text that receives the keys and the values.
    pub kv: Held,
    /// The heads.
    pub heads: Heads,
    /// What is added to the mean of the squares.
    pub epsilon: f32,
}

impl Kernel for Positions {
    fn entry(&self) -> Entry {
        Entry { file: "striped/positions", name: "positions" }
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn memory(&self) -> u64 {
        LANES * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let mut constants = self.heads.constants();
        constants.push(("EPSILON", Constant::Float(self.epsilon)));
        constants
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.heads.queries + self.heads.keys, 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.text),
            Binding::write(1, self.projected),
            Binding::read(2, self.query_gain),
            Binding::read(3, self.key_gain),
            Binding::read(4, self.turns),
            Binding::write(5, self.kv),
        ]
    }

    /// The attention works on the same heads: this check stands for it.
    fn check(&self) -> Result<(), Misfit> {
        for rule in [Rule::PowerOfTwo, Rule::AtLeast(PAIR), Rule::AtMost(PAIR * LANES)] {
            rule.check("the values of a head of attention", self.heads.values)?;
        }
        Ok(())
    }
}
