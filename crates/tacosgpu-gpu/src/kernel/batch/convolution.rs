//! The causal convolution of a recurrent block, over the tokens of a batch.
use crate::kernel::{Binding, Constant, Convolution, Entry, Kernel, Misfit, Row};

/// Each channel of the projections of a batch, mixed with its last values, token after token.
pub struct BatchConvolution {
    /// The convolution of the first token: its memory is carried from one token to the next.
    pub one: Convolution,
    /// The word of the tokens of the batch.
    pub count: Row,
}

impl Kernel for BatchConvolution {
    fn entry(&self) -> Entry {
        shader!("batch/convolution").entry("batch_convolution")
    }

    fn name(&self) -> String {
        format!("batch_{}", self.one.name())
    }

    fn lanes(&self) -> u64 {
        self.one.lanes()
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        self.one.constants()
    }

    fn groups(&self, most: u64) -> [u64; 2] {
        self.one.groups(most)
    }

    fn bindings(&self) -> Vec<Binding> {
        let mut bindings = self.one.bindings();
        bindings.push(Binding::read(4, self.count));
        bindings
    }

    fn check(&self) -> Result<(), Misfit> {
        self.one.check()
    }
}
