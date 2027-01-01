//! A block of attention: it keeps the keys and values of every token.
use super::common::Common;
use super::tables::{table, Enter, Ready};
use crate::kernel::{Head, Keys, Look, Queries, Row, Step, Steps, Table, WORD};
use crate::kernel::{Mix, Score, Share, Whole};
use crate::plan::sizes::{product, Overflow};
use crate::plan::{Draft, Part, Place, PlanRefusal, Stage};

/// The mixer of a block of attention.
pub struct Attention {
    common: Common,
    enter: Enter,
    ready: Ready,
    query_table: Table,
    key_table: Table,
    value_table: Table,
    output: Table,
    query_gain: Row,
    keys: Keys,
    look: Look,
}

impl Attention {
    /// The mixer of block `block`, with its weights and what it keeps of the text.
    pub fn new(draft: &mut Draft, common: &Common, block: usize) -> Result<Self, PlanRefusal> {
        let figures = common.figures;
        let (wide, rotary) = (figures.embedding, figures.rotary);
        let (heads, key_heads, head) = (figures.heads, figures.key_value_heads, figures.head);
        let past = |name: &'static str| move |over: Overflow| over.of(name, None);
        let mixed = product(&[heads, head]).map_err(past("mixed"))?;
        let kept = product(&[key_heads, head]).map_err(past("key"))?;
        let (own, weights) = (Some(block), Part::Weights);
        // The keys of a token, then its values, as 32-bit floats: one place follows another.
        let bytes = product(&[2, kept, WORD]).map_err(past(Place::NAME))?;
        let kv = draft.keep(block, Place { bytes, step: 1 });
        let turns = draft.shared(Part::Sent, "turns", &[common.steps, rotary])?;
        let text = common.text;
        Ok(Self {
            common: *common,
            enter: Enter::new(draft, common, own, "attn_norm.weight")?,
            ready: Ready::new(draft, common, mixed)?,
            query_table: table(draft, own, "attn_q.weight", [wide, figures.query_rows])?,
            key_table: table(draft, own, "attn_k.weight", [wide, kept])?,
            value_table: table(draft, own, "attn_v.weight", [wide, kept])?,
            output: table(draft, own, "attn_output.weight", [mixed, wide])?,
            query_gain: draft.row(weights, own, "attn_q_norm.weight", &[head])?,
            keys: Keys {
                text,
                keys: draft.shared(Part::Working, "key", &[kept])?,
                gain: draft.row(weights, own, "attn_k_norm.weight", &[head])?,
                turns,
                values: draft.shared(Part::Working, "value", &[kept])?,
                kv,
                head: Head { values: head, rotary, epsilon: figures.epsilon },
            },
            look: Look {
                text,
                query: draft.shared(Part::Working, "query", &[mixed])?,
                projected: draft.shared(Part::Working, "projected", &[figures.query_rows])?,
                kv,
                shares: draft.shared(Part::Text, "shares", &Look::shares(heads, common.context))?,
                into: draft.shared(Part::Working, "mixed", &[mixed])?,
                head,
                key_heads,
                context: common.context,
                scale: figures.scale,
            },
        })
    }
}

impl Stage for Attention {
    fn steps(&self) -> Steps {
        let Self { enter, ready, keys, look, .. } = self;
        let (Look { projected, query, into, .. }, Keys { text, turns, head, .. }) = (*look, *keys);
        let mut steps = enter.steps();
        steps.extend([
            enter.ready.product(self.query_table, projected).into(),
            enter.ready.product(self.key_table, keys.keys).into(),
            enter.ready.product(self.value_table, keys.values).into(),
            Queries { text, projected, gain: self.query_gain, turns, into: query, head }.into(),
            (*keys).into(),
            Step::attention(Whole(*look), Score(*look), Share(*look), Mix(*look)),
        ]);
        steps.extend(ready.take(into));
        steps.push(ready.added(self.output, self.common.hidden).into());
        steps
    }
}
