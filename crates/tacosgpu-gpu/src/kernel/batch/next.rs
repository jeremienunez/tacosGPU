//! On to the place after a batch.
use crate::kernel::{Binding, Entry, Kernel, Next, Row};

/// The place of the text moves on by the tokens of a batch.
pub struct BatchNext {
    /// The step of one token.
    pub one: Next,
    /// The word of the tokens of the batch.
    pub count: Row,
}

impl Kernel for BatchNext {
    fn entry(&self) -> Entry {
        shader!("batch/next").entry("batch_next")
    }

    fn name(&self) -> String {
        format!("batch_{}", self.one.name())
    }

    fn lanes(&self) -> u64 {
        self.one.lanes()
    }

    fn bindings(&self) -> Vec<Binding> {
        let mut bindings = self.one.bindings();
        bindings.push(Binding::read(1, self.count));
        bindings
    }
}
