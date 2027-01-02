//! What a token runs, and what a batch does: the calls of the kernels, and what each is given.
use crate::kernel::batch::Follows;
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
    /// What closes the pages that the blocks keep, once the token that fills one is read:
    /// nothing where places are kept one by one. Its calls are not among those of a token.
    pub closing: Vec<Step<Call>>,
    /// The computations of a batch, in their order: nothing without one. Their calls follow the
    /// number of its tokens, and `Plan::together` gives them.
    pub batch: Vec<Follows<Call>>,
}

impl Work {
    /// Every call that a token may run, in order, both ends and the closing of a page included,
    /// then every call that a batch may run, for every number of its tokens.
    pub fn calls(&self) -> impl Iterator<Item = &Call> {
        self.one_token().chain(self.batch.iter().flat_map(Follows::each))
    }

    /// Every call that a token alone may run, in order, then those that close a page after it.
    pub(super) fn one_token(&self) -> impl Iterator<Item = &Call> {
        let ends = self.choice.iter().chain(&self.no_choice).chain(&self.closing);
        self.start.iter().chain(self.blocks.iter().flatten()).chain(ends).flat_map(Step::each)
    }
}
