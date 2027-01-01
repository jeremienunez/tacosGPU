//! A ternary table multiplied by the activations of a batch.
use crate::kernel::{spread, Binding, Constant, Entry, Kernel, Misfit, Product, Row, Rule};

/// One value for each row of a ternary table and each token of a batch.
pub struct BatchProduct {
    /// The product of the first token: `packed` and `into` have the length of one token, in
    /// buffers that hold those of the whole batch.
    pub one: Product,
    /// The word of the tokens of the batch.
    pub count: Row,
    /// The tokens that this call takes, which that word holds too: they give its groups.
    pub tokens: u64,
    /// The most tokens of a batch: how the packed rows are laid.
    pub batch: u64,
}

impl BatchProduct {
    /// The tokens of a packet, which a unit of work takes with one row of the table.
    pub const TOKENS: u64 = 8;

    /// The units of work of a call: a packet of tokens and a row of the table each.
    pub fn units(&self) -> u64 {
        self.one.table.rows * self.tokens.div_ceil(Self::TOKENS)
    }
}

impl Kernel for BatchProduct {
    fn entry(&self) -> Entry {
        shader!("batch/product").entry("batch_product")
    }

    fn name(&self) -> String {
        format!("batch_{}", self.one.name())
    }

    fn lanes(&self) -> u64 {
        self.one.lanes()
    }

    /// The part of each lane, for each token of the packet.
    fn memory(&self) -> u64 {
        self.one.memory() * Self::TOKENS
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let mut constants = self.one.constants();
        constants.push(("BATCH", Constant::Count(self.batch)));
        constants
    }

    fn groups(&self, most: u64) -> [u64; 2] {
        spread(self.units().div_ceil(self.lanes() / Product::SHARING), most)
    }

    fn bindings(&self) -> Vec<Binding> {
        let mut bindings = self.one.bindings();
        bindings.push(Binding::read(4, self.count));
        bindings
    }

    fn check(&self) -> Result<(), Misfit> {
        self.one.check()?;
        Rule::AtLeast(1).check("the tokens of a call", self.tokens)?;
        Rule::AtMost(self.batch).check("the tokens of a call", self.tokens)
    }
}
