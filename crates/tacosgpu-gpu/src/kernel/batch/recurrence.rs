//! The memory of a recurrent block, over the tokens of a batch.
use crate::kernel::{Binding, Constant, Entry, Kernel, Misfit, Recurrence, Row, Rule};

/// One step of the memory for each token of a batch, in their order.
pub struct BatchRecurrence {
    /// The step of the first token: its memory is carried from one token to the next.
    pub one: Recurrence,
    /// The word of the tokens of the batch.
    pub count: Row,
    /// The most tokens of a batch: the shader runs its barriers for as many.
    pub batch: u64,
}

impl Kernel for BatchRecurrence {
    fn entry(&self) -> Entry {
        shader!("batch/recurrence").entry("batch_recurrence")
    }

    fn name(&self) -> String {
        format!("batch:{}", self.one.name())
    }

    fn lanes(&self) -> u64 {
        self.one.lanes()
    }

    fn memory(&self) -> u64 {
        self.one.memory()
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        let heads = self.one.into.values() / self.one.state;
        let mut constants = self.one.constants();
        constants.extend([
            ("VALUE_HEADS", Constant::Count(heads)),
            ("PROJECTED", Constant::Count(self.one.projected.values())),
            ("BATCH", Constant::Count(self.batch)),
        ]);
        constants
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
        self.one.check()?;
        Rule::AtLeast(1).check("the tokens of a batch", self.batch)
    }
}
