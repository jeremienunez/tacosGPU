//! The keys and values kept as floats of 32 bits: one place after the other.
use super::{Given, Keeping, Seen};
use crate::kernel::{Head, Held, Keys, Look, Mix, Row, Score, Share, Step, Steps, Whole, WORD};
use crate::plan::sizes::product;
use crate::plan::{Draft, Part, Place, PlanRefusal};

/// What one block keeps and reads back, as it is.
pub struct Exact {
    gain: Row,
    turns: Row,
    head: Head,
    /// A piece of the keys and values of the text.
    kv: Held,
    /// One share for each place of the context and each head.
    shares: Row,
    key_heads: u64,
    context: u64,
    scale: f32,
}

impl Exact {
    /// What the block keeps of the text, and the shares that it takes from it.
    pub fn new(draft: &mut Draft, given: Given) -> Result<Self, PlanRefusal> {
        let Given { common, block, gain, turns, head } = given;
        let figures = common.figures;
        let key_heads = figures.key_value_heads;
        // The keys of a token, then its values: one place follows another.
        let bytes = product(&[2, key_heads, head.values, WORD]);
        let bytes = bytes.map_err(|over| over.of(Place::NAME, None))?;
        let kv = draft.keep(block, Place { bytes, step: 1 });
        let context = common.choices.context;
        let shares = draft.shared(Part::Text, "shares", &Look::shares(figures.heads, context))?;
        let scale = figures.scale;
        Ok(Self { gain, turns, head, kv, shares, key_heads, context, scale })
    }
}

impl Keeping for Exact {
    fn steps(&self, seen: &Seen) -> Steps {
        let Self { gain, turns, head, kv, shares, key_heads, context, scale } = *self;
        let Seen { text, projected, query, keys, values, into } = *seen;
        let keep = Keys { text, keys, gain, turns, values, kv, head };
        let head = head.values;
        let look =
            Look { text, query, projected, kv, shares, into, head, key_heads, context, scale };
        vec![keep.into(), Step::attention(Whole(look), Score(look), Share(look), Mix(look))]
    }
}
