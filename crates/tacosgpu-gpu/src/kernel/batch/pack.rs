//! Activations of a batch rounded to 8 bits: what its products receive.
use crate::kernel::{Binding, Constant, Entry, Kernel, Misfit, Pack, Rule};

/// The rows of a batch rounded as `Pack` rounds one, then stored as signed bytes. It is a kernel
/// by place: the second axis of its groups is the rank of the token, set by the caller.
pub struct PackBytes {
    /// The rounding of the first token: `row` and `into` have the length of one token, in
    /// buffers that hold those of the whole batch.
    pub one: Pack,
    /// The most tokens of a batch: how the packed rows are laid.
    pub batch: u64,
}

impl Kernel for PackBytes {
    fn entry(&self) -> Entry {
        shader!("activations").entry("pack_bytes")
    }

    fn name(&self) -> String {
        format!("pack_bytes:{}", self.one.row.values())
    }

    fn lanes(&self) -> u64 {
        self.one.lanes()
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let mut constants = self.one.constants();
        constants.push(("BATCH", Constant::Count(self.batch)));
        constants
    }

    fn groups(&self, most: u64) -> [u64; 2] {
        self.one.groups(most)
    }

    fn bindings(&self) -> Vec<Binding> {
        self.one.bindings()
    }

    fn check(&self) -> Result<(), Misfit> {
        self.one.check()?;
        Rule::AtLeast(1).check("the tokens of a batch", self.batch)
    }
}
