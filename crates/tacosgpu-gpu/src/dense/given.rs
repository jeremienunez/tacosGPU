//! What every kernel of this family is given: the same five bindings.
use super::arena;
use super::figures::Figures;
use super::tables::Table;
use crate::kernel::{Binding, Held, Row, WORD};
use crate::plan::sizes::{product, Overflow};
use crate::plan::{Choices, Draft, Part, Place, PlanRefusal};

/// The arena is taken by pages of this many bytes.
const PAGE: u64 = 65_536;
/// The places whose keys are laid together.
const STRIPE: u64 = 32;

/// The five bindings of a call. A kernel reads those that it needs.
#[derive(Debug, Clone, Copy)]
pub struct Given {
    arena: Row,
    table: Row,
    gains: Held,
    turns: Row,
    kv: Held,
}

impl Given {
    /// The bindings, by the numbers of the shaders.
    pub fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::write(0, self.arena),
            Binding::read(1, self.table),
            Binding::read(2, self.gains),
            Binding::read(3, self.turns),
            Binding::write(4, self.kv),
        ]
    }
}

/// The buffers that the blocks share, or that they have a zone or a piece of.
pub struct Common {
    arena: Row,
    /// The gains of each block, then those of the last norm.
    gains: Vec<Held>,
    turns: Row,
    kv: Vec<Held>,
}

impl Common {
    /// The rows of a text of `choices.context` places, and the gains of every block.
    pub fn new(
        draft: &mut Draft,
        figures: &Figures,
        choices: &Choices,
    ) -> Result<Self, PlanRefusal> {
        let (places, wide, head) = (choices.context, figures.embedding, figures.head);
        // The norm before the attention, those of the queries and of the keys, then the norm
        // before the feed-forward layer.
        let past =
            |part: Part, name: &'static str| move |over: Overflow| over.of(name, part.setting());
        let (weights, text) = (Part::Weights, Part::Text);
        let own = product(&[2, wide + head, WORD]).map_err(past(weights, "gains"))?;
        let last = product(&[wide, WORD]).map_err(past(weights, "gains"))?;
        let zones = (0..figures.blocks).map(|block| (format!("blk.{block}"), own));
        let zones = zones.chain([("output".to_owned(), last)]);
        let bytes = product(&[2, figures.keys(), WORD]).map_err(|over| over.of(Place::NAME, None));
        let place = Place { bytes: bytes?, step: STRIPE };
        let arena = arena::bytes(figures, places).map_err(past(text, "arena"))?;
        Ok(Self {
            gains: draft.zones(weights, "gains", zones)?,
            turns: draft.row(Part::Angles, None, "turns", &[places, head])?,
            arena: draft.buffer(text, None, "arena", arena, PAGE)?,
            kv: (0..figures.blocks).map(|block| draft.keep(block, place)).collect(),
        })
    }

    /// What a kernel of block `block` is given with `table`.
    pub fn block(&self, block: usize, table: &Table) -> Given {
        let (arena, turns) = (self.arena, self.turns);
        Given { arena, table: table.row, gains: self.gains[block], turns, kv: self.kv[block] }
    }

    /// What a kernel is given before the first block and after the last one. It needs a binding
    /// for the keys and values, and reads nothing there.
    pub fn end(&self, table: &Table) -> Given {
        let gains = self.gains[self.gains.len() - 1];
        Given { gains, ..self.block(0, table) }
    }
}
