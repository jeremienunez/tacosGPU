//! A block of attention: it keeps the keys and values of every token.
use super::common::Common;
use super::tables::{packets, table, Enter, Ready};
use crate::kernel::batch::Follows;
use crate::kernel::{Head, Kernel, Keys, Look, Queries, Row, Step, Steps, Table, WORD};
use crate::kernel::{Mix, Score, Share, Whole};
use crate::plan::sizes::{product, Overflow};
use crate::plan::{Batch, Choices, Draft, Part, Place, PlanRefusal, Stage, Together};

/// The mixer of a block of attention.
pub struct Attention {
    hidden: Row,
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
        let own = Some(block);
        // The keys of a token, then its values, as 32-bit floats: one place follows another.
        let bytes = product(&[2, kept, WORD]).map_err(past(Place::NAME))?;
        let kv = draft.keep(block, Place { bytes, step: 1 });
        let Choices { context, steps, .. } = *common.choices;
        let text = common.text;
        let turns = draft.shared(Part::Sent, "turns", &[steps, rotary])?;
        Ok(Self {
            hidden: common.hidden,
            enter: Enter::new(draft, common, own, "attn_norm.weight")?,
            ready: Ready::new(draft, common, mixed)?,
            query_table: table(draft, own, "attn_q.weight", [wide, figures.query_rows])?,
            key_table: table(draft, own, "attn_k.weight", [wide, kept])?,
            value_table: table(draft, own, "attn_v.weight", [wide, kept])?,
            output: table(draft, own, "attn_output.weight", [mixed, wide])?,
            query_gain: draft.weight(own, "attn_q_norm.weight", &[head])?,
            keys: Keys {
                text,
                keys: draft.per_token("key", &[kept])?,
                gain: draft.weight(own, "attn_k_norm.weight", &[head])?,
                turns,
                values: draft.per_token("value", &[kept])?,
                kv,
                head: Head { values: head, rotary, epsilon: figures.epsilon },
            },
            look: Look {
                text,
                query: draft.per_token("query", &[mixed])?,
                projected: draft.per_token("projected", &[figures.query_rows])?,
                kv,
                shares: draft.shared(Part::Text, "shares", &Look::shares(heads, context))?,
                into: draft.per_token("mixed", &[mixed])?,
                head,
                key_heads,
                context,
                scale: figures.scale,
            },
        })
    }
}

impl Stage for Attention {
    fn steps(&self) -> Steps {
        let Self { enter, ready, keys, look, .. } = self;
        let mut steps = enter.steps();
        steps.extend([
            enter.ready.product(self.query_table, look.projected).into(),
            enter.ready.product(self.key_table, keys.keys).into(),
            enter.ready.product(self.value_table, keys.values).into(),
        ]);
        steps.extend(self.looked(look, keys));
        steps.extend(ready.take(look.into));
        steps.push(ready.added(self.output, self.hidden).into());
        steps
    }
}

impl Together for Attention {
    /// The products take all the tokens, then each one its turn: it keeps its keys and values,
    /// then looks at those of the text up to its own.
    fn together(
        &self,
        draft: &mut Draft,
        batch: &Batch,
    ) -> Result<Vec<Follows<Box<dyn Kernel>>>, PlanRefusal> {
        let Self { enter, ready, keys, look, .. } = self;
        let mut all = enter.together(batch);
        all.push(packets(|| enter.ready.product(self.query_table, look.projected), batch));
        all.push(packets(|| enter.ready.product(self.key_table, keys.keys), batch));
        all.push(packets(|| enter.ready.product(self.value_table, keys.values), batch));
        let mut cut = |row| draft.of_tokens(row);
        let (projected, query) = (cut(look.projected)?, cut(look.query)?);
        let (into, kept, values) = (cut(look.into)?, cut(keys.keys)?, cut(keys.values)?);
        let tokens = batch.places.iter().enumerate().map(|(token, &text)| {
            let (projected, query, into) = (projected[token], query[token], into[token]);
            let look = Look { text, projected, query, into, ..*look };
            let keys = Keys { text, keys: kept[token], values: values[token], ..*keys };
            self.looked(&look, &keys)
        });
        all.push(Follows::Alone(tokens.collect()));
        all.extend(ready.take_together(look.into, batch));
        all.push(packets(|| ready.added(self.output, self.hidden), batch));
        Ok(all)
    }
}

impl Attention {
    /// What one token does with the rows that its products gave: its queries, its keys, then
    /// what it takes from the text.
    fn looked(&self, look: &Look, keys: &Keys) -> Steps {
        let (Look { projected, query, .. }, Keys { text, turns, head, .. }) = (*look, *keys);
        let gain = self.query_gain;
        vec![
            Queries { text, projected, gain, turns, into: query, head }.into(),
            (*keys).into(),
            Step::attention(Whole(*look), Score(*look), Share(*look), Mix(*look)),
        ]
    }
}
