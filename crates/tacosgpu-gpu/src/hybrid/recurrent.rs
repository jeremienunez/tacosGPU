//! A recurrent block: it remembers the text in one size, however long it is.
use super::common::Common;
use super::figures::Figures;
use super::tables::{packets, table, Enter, Ready};
use crate::kernel::batch::{BatchConvolution, BatchRecurrence, Follows};
use crate::kernel::{Convolution, Heads, Kernel, Rates, Recurrence, Row, Steps, Table};
use crate::plan::{Batch, Draft, Part, PlanRefusal, Stage, Together};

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
            projected: draft.per_token("projected", &[projected])?,
            gates: draft.per_token("gates", &[inner])?,
            convolved: draft.per_token("convolved", &[projected])?,
            rates: draft.per_token("rates", &[Rates::values(heads)])?,
            reads: draft.per_token("reads", &[inner])?,
            mixed: draft.per_token("mixed", &[inner])?,
        })
    }
}

impl Stage for Recurrent {
    fn steps(&self) -> Steps {
        let Self { projected, gates, mixed, hidden, .. } = *self;
        let mut steps = self.enter.steps();
        steps.extend([
            self.enter.ready.product(self.projection, projected).into(),
            self.enter.ready.product(self.gate, gates).into(),
            self.rates().into(),
            self.convolution().into(),
            self.recurrence().into(),
            self.heads().into(),
        ]);
        steps.extend(self.inner.take(mixed));
        steps.push(self.inner.added(self.output, hidden).into());
        steps
    }
}

impl Together for Recurrent {
    /// The convolution and the memory go from one token to the next: one call of each takes
    /// them in their order.
    fn together(
        &self,
        _: &mut Draft,
        batch: &Batch,
    ) -> Result<Vec<Follows<Box<dyn Kernel>>>, PlanRefusal> {
        let Self { projected, gates, mixed, hidden, .. } = *self;
        let mut all = self.enter.together(batch);
        all.push(packets(|| self.enter.ready.product(self.projection, projected), batch));
        all.push(packets(|| self.enter.ready.product(self.gate, gates), batch));
        all.push(Follows::lines(self.rates()));
        let (one, count) = (self.convolution(), batch.count);
        all.push(Follows::once(BatchConvolution { one, count }));
        let one = self.recurrence();
        all.push(Follows::once(BatchRecurrence { one, count, batch: batch.tokens }));
        all.push(Follows::lines(self.heads()));
        all.extend(self.inner.take_together(mixed, batch));
        all.push(packets(|| self.inner.added(self.output, hidden), batch));
        Ok(all)
    }
}

impl Recurrent {
    fn rates(&self) -> Rates {
        let Self { normed, keep, write, speed, shift, rates, .. } = *self;
        Rates { row: normed, keep, write, speed, shift, into: rates }
    }

    fn convolution(&self) -> Convolution {
        let Self { projected, taps, last, convolved, figures, .. } = *self;
        let (memory, into, count) = (last, convolved, figures.taps);
        Convolution { row: projected, taps, memory, into, count }
    }

    fn recurrence(&self) -> Recurrence {
        let Self { convolved, rates, memory, reads, figures, .. } = *self;
        let (state, key_heads, epsilon) = (figures.state, figures.key_heads, figures.epsilon);
        Recurrence { projected: convolved, rates, memory, into: reads, state, key_heads, epsilon }
    }

    fn heads(&self) -> Heads {
        let Self { reads, gates, gain, mixed, figures, .. } = *self;
        let (key_heads, grouped, epsilon) = (figures.key_heads, figures.grouped, figures.epsilon);
        Heads { reads, gates, gain, into: mixed, key_heads, grouped, epsilon }
    }
}
