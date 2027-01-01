//! The second stage of a block.
use super::common::Common;
use super::tables::{table, Enter};
use crate::kernel::binary::{Goal, Table};
use crate::kernel::{Row, Steps};
use crate::plan::{Draft, PlanRefusal, Stage};

/// A feed-forward layer: two rows, one opens the other, then one row back.
pub struct FeedForward {
    common: Common,
    enter: Enter,
    /// The row that opens, then the one that it opens.
    gate_up: Table,
    opened: Row,
    down: Table,
}

impl FeedForward {
    /// The layer of block `block`, with its weights.
    pub fn new(draft: &mut Draft, common: &Common, block: usize) -> Result<Self, PlanRefusal> {
        let (wide, inside) = (common.figures.embedding, common.figures.feed_forward);
        let own = Some(block);
        let halves = [("ffn_gate.weight", inside), ("ffn_up.weight", inside)];
        Ok(Self {
            common: *common,
            enter: Enter::new(draft, common, own, "ffn_norm.weight")?,
            gate_up: table(draft, own, "gateUp", wide, &halves)?,
            opened: common.arena.input.first(inside),
            down: table(draft, own, "down", inside, &[("ffn_down.weight", wide)])?,
        })
    }
}

impl Stage for FeedForward {
    fn steps(&self) -> Steps {
        let Self { common, enter, gate_up, opened, down } = self;
        let mut steps = enter.through(*gate_up, *opened, Goal::Gated);
        steps.extend(common.ready.through(*opened, *down, common.arena.hidden, Goal::Added));
        steps
    }
}
