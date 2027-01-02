//! The queries and the keys of an attention block, turned to the position of their token.
use super::{Binding, Constant, Entry, Held, Kernel, Misfit, Row, Rule, Shader, WORD};

const SHADER: Shader = shader!("positions");

/// What the queries and the keys of a block have in common.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Head {
    /// The values of one head.
    pub values: u64,
    /// How many of them turn with the position.
    pub rotary: u64,
    /// What is added to the mean of the squares.
    pub epsilon: f32,
}

impl Head {
    pub(super) fn constants(&self) -> Vec<(&'static str, Constant)> {
        vec![
            ("HEAD", Constant::Count(self.values)),
            ("ROTARY", Constant::Count(self.rotary)),
            ("EPSILON", Constant::Float(self.epsilon)),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        Rule::PowerOfTwo.check("the values of a head of attention", self.values)
    }
}

/// The queries of a token, each head normalized then turned.
pub struct Queries {
    /// The words of the text: where the token is.
    pub text: Row,
    /// For each head its queries, then its gates.
    pub projected: Row,
    /// One gain for each value of a head.
    pub gain: Row,
    /// The turns of each place of the submission.
    pub turns: Row,
    /// The queries once turned.
    pub into: Row,
    /// The shape of a head.
    pub head: Head,
}

impl Kernel for Queries {
    fn entry(&self) -> Entry {
        SHADER.entry("queries")
    }

    fn lanes(&self) -> u64 {
        self.head.values
    }

    fn memory(&self) -> u64 {
        self.head.values * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        self.head.constants()
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.into.values() / self.head.values, 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.text),
            Binding::read(1, self.projected),
            Binding::read(2, self.gain),
            Binding::read(3, self.turns),
            Binding::write(4, self.into),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        self.head.check()
    }
}

/// The keys of a token, normalized and turned the same way, then kept with its values.
#[derive(Debug, Clone, Copy)]
pub struct Keys {
    /// The words of the text: where the token is, and where its piece ends.
    pub text: Row,
    /// The keys of every head.
    pub keys: Row,
    /// One gain for each value of a head.
    pub gain: Row,
    /// The turns of each place of the submission.
    pub turns: Row,
    /// The values of every head.
    pub values: Row,
    /// The piece of the text that receives both.
    pub kv: Held,
    /// The shape of a head.
    pub head: Head,
}

impl Keys {
    /// The heads of keys, which are also those of values.
    fn count(&self) -> u64 {
        self.keys.values() / self.head.values.max(1)
    }
}

impl Kernel for Keys {
    fn entry(&self) -> Entry {
        SHADER.entry("keys")
    }

    fn lanes(&self) -> u64 {
        self.head.values
    }

    fn memory(&self) -> u64 {
        self.head.values * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let mut constants = self.head.constants();
        constants.push(("KEY_HEADS", Constant::Count(self.count())));
        constants
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        [self.count(), 1]
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.text),
            Binding::read(1, self.keys),
            Binding::read(2, self.gain),
            Binding::read(3, self.turns),
            Binding::read(5, self.values),
            Binding::write(6, self.kv),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        self.head.check()
    }
}
