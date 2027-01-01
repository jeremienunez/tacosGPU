//! What a token runs: the calls of the kernels, and what each one is given.
use crate::kernel::{Held, Step};

/// One call of a kernel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// The kernel, by its place among the pipelines of the plan.
    pub pipeline: usize,
    /// The groups along the two axes.
    pub groups: [u32; 2],
    /// What each binding is given, in the order of the slots of the pipeline.
    pub held: Vec<Held>,
}

/// The work of one token, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Work {
    /// Before the first block.
    pub start: Vec<Step<Call>>,
    /// Each block.
    pub blocks: Vec<Vec<Step<Call>>>,
    /// After the last block, when the scores choose the next token.
    pub choice: Vec<Step<Call>>,
    /// After the last block, when the next token is known.
    pub no_choice: Vec<Step<Call>>,
}

impl Work {
    /// Every call that a token may run, in order, both ends included.
    pub fn calls(&self) -> impl Iterator<Item = &Call> {
        let ends = self.choice.iter().chain(&self.no_choice);
        self.start.iter().chain(self.blocks.iter().flatten()).chain(ends).flat_map(Step::each)
    }
}
