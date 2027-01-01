//! The second stage of every block.
use super::common::Common;
use super::tables::{table, Enter, Ready};
use crate::kernel::{Gate, Row, Steps, Table};
use crate::plan::{Draft, Part, PlanRefusal, Stage};

/// A feed-forward layer: two rows, one opens the other, then one row back.
pub struct FeedForward {
    hidden: Row,
    enter: Enter,
    ready: Ready,
    gate: Table,
    up: Table,
    down: Table,
    gates: Row,
    opened: Row,
}

impl FeedForward {
    /// The layer of block `block`, with its weights.
    pub fn new(draft: &mut Draft, common: &Common, block: usize) -> Result<Self, PlanRefusal> {
        let (wide, inside) = (common.figures.embedding, common.figures.feed_forward);
        let own = Some(block);
        Ok(Self {
            hidden: common.hidden,
            enter: Enter::new(draft, common, own, "post_attention_norm.weight")?,
            ready: Ready::new(draft, common, inside)?,
            gate: table(draft, own, "ffn_gate.weight", [wide, inside])?,
            up: table(draft, own, "ffn_up.weight", [wide, inside])?,
            down: table(draft, own, "ffn_down.weight", [inside, wide])?,
            gates: draft.shared(Part::Working, "gates", &[inside])?,
            opened: draft.shared(Part::Working, "up", &[inside])?,
        })
    }
}

impl Stage for FeedForward {
    fn steps(&self) -> Steps {
        let Self { hidden, enter, ready, gate, up, down, gates, opened } = self;
        let mut steps = enter.steps();
        steps.extend([
            enter.ready.product(*gate, *gates).into(),
            enter.ready.product(*up, *opened).into(),
            Gate { gates: *gates, up: *opened }.into(),
        ]);
        steps.extend(ready.take(*gates));
        steps.push(ready.added(*down, *hidden).into());
        steps
    }
}
