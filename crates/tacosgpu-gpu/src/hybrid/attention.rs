//! A block of attention: it keeps the keys and values of every token.
use super::common::Common;
use super::keeping::{Exact, Given, Keeping, Seen};
use super::tables::{packets, table, Enter, Ready};
use crate::kernel::batch::Follows;
use crate::kernel::{Head, Kernel, Queries, Row, Steps, Table};
use crate::plan::sizes::{product, Overflow};
use crate::plan::{Batch, Draft, Part, PlanRefusal, Stage, Together};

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
    turns: Row,
    head: Head,
    /// How the block keeps the keys and values of the text, and reads them.
    keeping: Box<dyn Keeping>,
    /// The rows of one token.
    seen: Seen,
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
        let turns = draft.shared(Part::Sent, "turns", &[common.choices.steps, rotary])?;
        let enter = Enter::new(draft, common, own, "attn_norm.weight")?;
        let ready = Ready::new(draft, common, mixed)?;
        let query_table = table(draft, own, "attn_q.weight", [wide, figures.query_rows])?;
        let key_table = table(draft, own, "attn_k.weight", [wide, kept])?;
        let value_table = table(draft, own, "attn_v.weight", [wide, kept])?;
        let output = table(draft, own, "attn_output.weight", [mixed, wide])?;
        let query_gain = draft.weight(own, "attn_q_norm.weight", &[head])?;
        let keys = draft.per_token("key", &[kept])?;
        let gain = draft.weight(own, "attn_k_norm.weight", &[head])?;
        let values = draft.per_token("value", &[kept])?;
        let query = draft.per_token("query", &[mixed])?;
        let projected = draft.per_token("projected", &[figures.query_rows])?;
        let head = Head { values: head, rotary, epsilon: figures.epsilon };
        let given = Given { common: *common, block, gain, turns, head };
        let keeping = Box::new(Exact::new(draft, given)?);
        let into = draft.per_token("mixed", &[mixed])?;
        Ok(Self {
            hidden: common.hidden,
            enter,
            ready,
            query_table,
            key_table,
            value_table,
            output,
            query_gain,
            turns,
            head,
            keeping,
            seen: Seen { text: common.text, projected, query, keys, values, into },
        })
    }
}

impl Stage for Attention {
    fn steps(&self) -> Steps {
        let Self { enter, ready, seen, .. } = self;
        let mut steps = enter.steps();
        steps.extend([
            enter.ready.product(self.query_table, seen.projected).into(),
            enter.ready.product(self.key_table, seen.keys).into(),
            enter.ready.product(self.value_table, seen.values).into(),
        ]);
        steps.extend(self.looked(seen));
        steps.extend(ready.take(seen.into));
        steps.push(ready.added(self.output, self.hidden).into());
        steps
    }

    fn closing(&self) -> Steps {
        self.keeping.closing()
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
        let Self { enter, ready, seen, .. } = self;
        let mut all = enter.together(batch);
        all.push(packets(|| enter.ready.product(self.query_table, seen.projected), batch));
        all.push(packets(|| enter.ready.product(self.key_table, seen.keys), batch));
        all.push(packets(|| enter.ready.product(self.value_table, seen.values), batch));
        let mut cut = |row| draft.of_tokens(row);
        let (projected, query) = (cut(seen.projected)?, cut(seen.query)?);
        let (into, kept, values) = (cut(seen.into)?, cut(seen.keys)?, cut(seen.values)?);
        let tokens = batch.places.iter().enumerate().map(|(token, &text)| {
            let (projected, query, into) = (projected[token], query[token], into[token]);
            let (keys, values) = (kept[token], values[token]);
            self.looked(&Seen { text, projected, query, keys, values, into })
        });
        all.push(Follows::Alone(tokens.collect()));
        all.extend(ready.take_together(seen.into, batch));
        all.push(packets(|| ready.added(self.output, self.hidden), batch));
        Ok(all)
    }
}

impl Attention {
    /// What one token does with the rows that its products gave: its queries, then what the
    /// way of keeping does with its keys, its values and the text.
    fn looked(&self, seen: &Seen) -> Steps {
        let Seen { text, projected, query, .. } = *seen;
        let Self { query_gain: gain, turns, head, .. } = *self;
        let queries = Queries { text, projected, gain, turns, into: query, head };
        let mut steps: Steps = vec![queries.into()];
        steps.extend(self.keeping.steps(seen));
        steps
    }
}
