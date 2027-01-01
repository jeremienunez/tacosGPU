//! What the kernels of an attention look at.
use super::attention::LANES;
use super::{Constant, Held, Misfit, Row, Rule};

/// The values of a head that a lane reads at once, and those that it gives.
const READ: u64 = 4;
const GIVEN: u64 = 2;
/// What a head keeps after its shares: their sum, and the place where it stands.
const KEPT: u64 = 2;

/// The rows and the shape that the four kernels work on.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    /// The words of the text: where the token is.
    pub text: Row,
    /// The queries of every head.
    pub query: Row,
    /// For each head its queries, then its gates.
    pub projected: Row,
    /// A piece of the keys and values of the text.
    pub kv: Held,
    /// One share for each place of the context and each head.
    pub shares: Row,
    /// What each head takes.
    pub into: Row,
    /// The values of one head.
    pub head: u64,
    /// The heads of keys: each one serves as many heads of queries.
    pub key_heads: u64,
    /// The places of the context.
    pub context: u64,
    /// What a score is multiplied by.
    pub scale: f32,
}

impl Look {
    /// The values that `heads` heads keep for a context of `places` places.
    pub const fn shares(heads: u64, places: u64) -> [u64; 2] {
        [heads, places + KEPT]
    }

    pub(super) fn heads(&self) -> u64 {
        self.query.values() / self.head.max(1)
    }

    pub(super) fn check(&self) -> Result<(), Misfit> {
        let dimension = "the values of a head of attention";
        Rule::MultipleOf(READ).check(dimension, self.head)?;
        Rule::AtMost(GIVEN * LANES).check(dimension, self.head)
    }

    /// The constants of a kernel that reads the keys or the values.
    pub(super) fn constants(&self) -> Vec<(&'static str, Constant)> {
        vec![
            ("HEAD", Constant::Count(self.head)),
            ("HEADS", Constant::Count(self.heads())),
            ("KEY_HEADS", Constant::Count(self.key_heads)),
            ("CONTEXT", Constant::Count(self.context)),
        ]
    }

    /// Those of a kernel that gives scores.
    pub(super) fn scaled(&self) -> Vec<(&'static str, Constant)> {
        let mut constants = self.constants();
        constants.push(("SCALE", Constant::Float(self.scale)));
        constants
    }
}
