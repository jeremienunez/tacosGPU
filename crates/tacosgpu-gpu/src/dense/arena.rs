//! The rows of a text, all in one buffer: the arena.
use super::figures::Figures;
use crate::kernel::binary::Pack;
use crate::kernel::{Look, Row, Shortlist};
use crate::plan::sizes::sum;
use crate::plan::{Draft, Part, PlanRefusal};

/// The arena is taken by pages of this many bytes.
const PAGE: u64 = 65_536;
/// The words of a text before its tokens, and the one after them, as in `hybrid`.
const BEFORE: u64 = 4;
const AFTER: u64 = 1;

/// The rows that go from one stage to the next.
#[derive(Debug, Clone, Copy)]
pub struct Arena {
    /// The words of the text: where the token is, then every token.
    pub tokens: Row,
    /// The row of the token, which every stage reads and adds to.
    pub hidden: Row,
    /// What the next table takes, before it is brought to its form.
    pub input: Row,
    /// The queries of the token, its keys, then its values.
    pub projected: Row,
    /// What the next table takes, in its form.
    pub ready: Row,
    /// The score of every token of the vocabulary.
    pub logits: Row,
    /// The best of them.
    pub winners: Row,
    /// What each head takes of each place of the context.
    pub shares: Row,
}

impl Arena {
    /// The rows of a text of `context` places.
    pub fn new(draft: &mut Draft, figures: &Figures, context: u64) -> Result<Self, PlanRefusal> {
        let (part, name) = (Part::Text, "tokens");
        let words = sum([BEFORE, context, AFTER]).map_err(|over| over.of(name, part.setting()))?;
        let (widest, vocabulary) = (figures.widest(), figures.vocabulary);
        let arena = draft.shelf(part, "arena", PAGE)?;
        let mut row = |name, counts: &[u64]| draft.zone(arena, None, name, counts);
        Ok(Self {
            tokens: row(name, &[words])?,
            hidden: row("hidden", &[figures.embedding])?,
            input: row("input", &[widest])?,
            projected: row("projected", &[figures.projected()])?,
            ready: row("ready", &[Pack::words(widest)])?,
            logits: row("logits", &[vocabulary])?,
            winners: row("winners", &[Shortlist::winners(vocabulary)])?,
            shares: row("shares", &Look::shares(figures.heads, context))?,
        })
    }
}
