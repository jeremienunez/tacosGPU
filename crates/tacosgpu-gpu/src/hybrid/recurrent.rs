//! A recurrent block: it remembers the text in one size, however long it is.
use super::common::Common;
use super::figures::Figures;
use super::tables::{table, Enter, Ready};
use crate::kernel::{Convolution, Heads, Rates, Recurrence, Row, Steps, Table};
use crate::plan::{Draft, Part, PlanRefusal, Stage};

/// The mixer of a recurrent block: a projection of the token, convolved with the last ones,
/// then written in a memory and read there.
pub struct Recurrent {
    figures: Figures,
    hidden: Row,
    normed: Row,
    enter: Enter,
    inner: Ready,
    projection: Table,
    gate: Table,
    output: Table,
    keep: Row,
    write: Row,
    speed: Row,
    shift: Row,
    taps: Row,
    gain: Row,
    /// What the block remembers: the last projections, then one square for each head.
    last: Row,
    memory: Row,
    projected: Row,
    gates: Row,
    convolved: Row,
    rates: Row,
    reads: Row,
    mixed: Row,
}

impl Recurrent {
    /// The mixer of block `block`, with its weights and its memories.
    pub fn new(draft: &mut Draft, common: &Common, block: usize) -> Result<Self, PlanRefusal> {
        let figures = common.figures;
        let (wide, inner, projected) = (figures.embedding, figures.inner, figures.projected);
        let (state, heads, taps) = (figures.state, figures.value_heads, figures.taps);
        let own = Some(block);
        Ok(Self {
            figures,
            hidden: common.hidden,
            normed: common.normed,
            enter: Enter::new(draft, common, own, "attn_norm.weight")?,
            inner: Ready::new(draft, common, inner)?,
            projection: table(draft, own, "attn_qkv.weight", [wide, projected])?,
            gate: table(draft, own, "attn_gate.weight", [wide, inner])?,
            output: table(draft, own, "ssm_out.weight", [inner, wide])?,
            keep: draft.weight(own, "ssm_alpha.weight", &[wide, heads])?,
            write: draft.weight(own, "ssm_beta.weight", &[wide, heads])?,
            speed: draft.weight(own, "ssm_a", &[heads])?,
            shift: draft.weight(own, "ssm_dt.bias", &[heads])?,
            taps: draft.weight(own, "ssm_conv1d.weight", &[taps, projected])?,
            gain: draft.weight(own, "ssm_norm.weight", &[state])?,
            last: draft.row(
                Part::Memories,
                own,
                "convolution",
                &[taps.saturating_sub(1), projected],
            )?,
            memory: draft.row(Part::Memories, own, "recurrent", &[heads, state, state])?,
            projected: draft.shared(Part::Working, "projected", &[projected])?,
            gates: draft.shared(Part::Working, "gates", &[inner])?,
            convolved: draft.shared(Part::Working, "convolved", &[projected])?,
            rates: draft.shared(Part::Working, "rates", &[Rates::values(heads)])?,
            reads: draft.shared(Part::Working, "reads", &[inner])?,
            mixed: draft.shared(Part::Working, "mixed", &[inner])?,
        })
    }
}

impl Stage for Recurrent {
    fn steps(&self) -> Steps {
        let Self { keep, write, speed, shift, taps, gain, last, memory, .. } = *self;
        let Self { projected, gates, convolved, rates, reads, mixed, .. } = *self;
        let Self { figures, hidden, normed, .. } = *self;
        let (state, key_heads, epsilon) = (figures.state, figures.key_heads, figures.epsilon);
        let (grouped, count) = (figures.grouped, figures.taps);
        let mut steps = self.enter.steps();
        steps.extend([
            self.enter.ready.product(self.projection, projected).into(),
            self.enter.ready.product(self.gate, gates).into(),
            Rates { row: normed, keep, write, speed, shift, into: rates }.into(),
            Convolution { row: projected, taps, memory: last, into: convolved, count }.into(),
            Recurrence {
                projected: convolved,
                rates,
                memory,
                into: reads,
                state,
                key_heads,
                epsilon,
            }
            .into(),
            Heads { reads, gates, gain, into: mixed, key_heads, grouped, epsilon }.into(),
        ]);
        steps.extend(self.inner.take(mixed));
        steps.push(self.inner.added(self.output, hidden).into());
        steps
    }
}
