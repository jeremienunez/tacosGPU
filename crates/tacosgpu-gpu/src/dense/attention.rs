//! The attention of a block: it keeps the keys and values of every token.
use super::common::Common;
use super::tables::{table, Enter};
use crate::kernel::binary::{Goal, Table};
use crate::kernel::striped::{Heads, Look, Positions, STRIPE};
use crate::kernel::{Steps, WORD};
use crate::plan::sizes::product;
use crate::plan::{Draft, Place, PlanRefusal, Stage};

/// The first stage of a block.
pub struct Attention {
    common: Common,
    enter: Enter,
    /// The queries, the keys and the values of every head.
    projection: Table,
    positions: Positions,
    look: Look,
    output: Table,
}

impl Attention {
    /// The attention of block `block`, with its weights and what it keeps of the text.
    pub fn new(draft: &mut Draft, common: &Common, block: usize) -> Result<Self, PlanRefusal> {
        let Common { figures, context, arena, gains, turns, .. } = *common;
        let (wide, mixed, own) = (figures.embedding, figures.queries(), Some(block));
        let (values, scale, epsilon) = (figures.head, figures.scale, figures.epsilon);
        let heads = Heads { values, queries: figures.heads, keys: figures.key_value_heads };
        let bytes = product(&[2, figures.keys(), WORD, STRIPE]);
        let bytes = bytes.map_err(|over| over.of(Place::NAME, None))?;
        let kv = draft.keep(block, Place { bytes, step: STRIPE });
        let (text, projected) = (arena.tokens, arena.projected);
        let (shares, into) = (arena.shares, arena.input.first(mixed));
        let keys = figures.keys();
        let projected_by =
            [("attn_q.weight", mixed), ("attn_k.weight", keys), ("attn_v.weight", keys)];
        Ok(Self {
            common: *common,
            enter: Enter::new(draft, common, own, "attn_norm.weight")?,
            projection: table(draft, own, "qkv", wide, &projected_by)?,
            positions: Positions {
                text,
                projected,
                query_gain: draft.weight_zone(gains, own, "attn_q_norm.weight", &[values])?,
                key_gain: draft.weight_zone(gains, own, "attn_k_norm.weight", &[values])?,
                turns,
                kv,
                heads,
                epsilon,
            },
            look: Look { text, projected, kv, shares, into, heads, context, scale },
            output: table(draft, own, "out", mixed, &[("attn_output.weight", wide)])?,
        })
    }
}

impl Stage for Attention {
    fn steps(&self) -> Steps {
        let Self { common, enter, projection, positions, look, output } = self;
        let mut steps = enter.through(*projection, positions.projected, Goal::Written);
        steps.extend([(*positions).into(), look.step()]);
        steps.extend(common.ready.through(look.into, *output, common.arena.hidden, Goal::Added));
        steps
    }
}
