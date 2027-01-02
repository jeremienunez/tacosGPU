//! The keys and values kept by pages: the page that fills in 16 bits, then each page closed in a
//! code of 4 or of 2 bits. `kernel::paged` says where the words of both are.
use super::{Given, Keeping, Seen};
use crate::kernel::paged::{
    ClosePage, GatherPages, KeepHalf, LeaveOpen, PageMean, Pages, ScoreOpen, ScorePages, PAGE,
};
use crate::kernel::{Head, Look, Row, Share, Step, Steps, Turn, Way, WORD};
use crate::plan::sizes::product;
use crate::plan::{Computed, Draft, Part, Place, PlanRefusal};
use tacosgpu_core::KvLevels;

/// What one block keeps in pages, and the rows that a token reads them back with.
pub struct Paged {
    /// The pages of the block. Each token gives them the words of its own place.
    pages: Pages,
    gain: Row,
    turns: Row,
    shape: Head,
    /// One share for each place of the context and each head.
    shares: Row,
    /// The signs that mix the queries of every head.
    signs: Row,
    /// The queries once mixed.
    folded: Row,
    /// What the lanes keep from one piece to the next.
    sums: Row,
    /// The mean of what each head takes from the closed pages.
    means: Row,
    /// What each head takes from their rows, mixed, then back.
    gathered: Row,
    unfolded: Row,
    scale: f32,
}

impl Paged {
    /// What the block keeps of the text in codes of `levels`, and what reads it.
    pub fn new(draft: &mut Draft, given: Given, levels: KvLevels) -> Result<Self, PlanRefusal> {
        let Given { common, block, gain, turns, head: shape } = given;
        let figures = common.figures;
        let (heads, key_heads, head) = (figures.heads, figures.key_value_heads, shape.values);
        // A page keeps the keys of each head, then its values.
        let bytes = product(&[2, key_heads, Pages::words(head, &levels), WORD]);
        let bytes = bytes.map_err(|over| over.of(Place::NAME, None))?;
        let closed = draft.keep(block, Place { bytes, step: PAGE });
        let context = common.choices.context;
        let open = draft.row(Part::Text, Some(block), "open", &Pages::open(head, key_heads))?;
        let shares = draft.shared(Part::Text, "shares", &Look::shares(heads, context))?;
        let mixed = product(&[heads, head]).map_err(|over| over.of("mixed", None))?;
        let signs =
            draft.computed(&format!("mix:{head}x{heads}"), mixed, Computed::Mix { head })?;
        // The tokens of a batch look at the text one after the other: they share these rows.
        let row = [heads, head];
        let folded = draft.shared(Part::Working, "folded", &row)?;
        let sums = draft.shared(Part::Working, "sums", &Pages::sums(heads, &levels))?;
        let means = draft.shared(Part::Working, "means", &row)?;
        let gathered = draft.shared(Part::Working, "gathered", &row)?;
        let unfolded = draft.shared(Part::Working, "unfolded", &row)?;
        let text = common.text;
        let pages = Pages { text, open, closed, levels, head, heads, key_heads, context };
        let scale = figures.scale;
        Ok(Self {
            pages,
            gain,
            turns,
            shape,
            shares,
            signs,
            folded,
            sums,
            means,
            gathered,
            unfolded,
            scale,
        })
    }

    /// The matrix and the signs of a head, one way or the other.
    fn turn(&self, way: Way, row: Row, into: Row) -> Turn {
        Turn { way, row, signs: self.signs, into, block: self.pages.head }
    }
}

impl Keeping for Paged {
    fn steps(&self, seen: &Seen) -> Steps {
        let Self { pages, gain, turns, shape, shares, folded, sums, means, .. } = *self;
        let Self { gathered, unfolded, scale, .. } = *self;
        let Seen { text, projected, query, keys, values, into } = *seen;
        let pages = Pages { text, ..pages };
        let look = Look {
            text,
            query,
            projected,
            kv: pages.closed,
            shares,
            into,
            head: pages.head,
            key_heads: pages.key_heads,
            context: pages.context,
            scale,
        };
        vec![
            KeepHalf { pages, keys, gain, turns, values, shape }.into(),
            self.turn(Way::Fold, query, folded).into(),
            Step::Pieces(Box::new(ScorePages { pages, query, folded, shares, scale })),
            ScoreOpen { pages, query, shares, scale }.into(),
            Share(look).into(),
            Step::Pieces(Box::new(GatherPages { pages, shares, sums, means, gathered })),
            self.turn(Way::Unfold, gathered, unfolded).into(),
            LeaveOpen { pages, projected, shares, unfolded, means, into }.into(),
        ]
    }

    fn closing(&self) -> Steps {
        let Self { pages, signs, .. } = *self;
        let signs = signs.first(pages.head);
        vec![PageMean { pages }.into(), ClosePage { pages, signs }.into()]
    }
}
