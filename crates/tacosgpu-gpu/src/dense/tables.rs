//! The binary tables of a file, as the kernels take them.
use super::figures::Figures;
use crate::kernel::Row;
use crate::plan::sizes::product;
use crate::plan::{full_name, Draft, Part, PlanRefusal};

/// The values of one block of a table: one scale for all of them.
pub const BLOCK: u64 = 128;
/// The bytes of a block: one plane of signs, then its scale on 16 bits.
const BYTES: u64 = 18;
/// The kernels read four words at once: a table that ended short of four would lose its last
/// scales.
const STEP: u64 = 16;

/// Where the values of a table go, by the number that the shader gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// The queries, the keys and the values of the token.
    Projected = 0,
    /// Added to the row of the token.
    Hidden = 1,
    /// The scores of the vocabulary.
    Scores = 2,
    /// Two halves, and one opens the other.
    Gated = 3,
}

/// A binary table on the card.
#[derive(Debug, Clone, Copy)]
pub struct Table {
    /// Its name in the plan, and that of its product.
    pub name: &'static str,
    /// The values that it gives.
    pub rows: u64,
    /// The blocks of one of its rows.
    pub width: u64,
    /// Where its values go.
    pub goal: Goal,
    /// Where it is.
    pub row: Row,
}

impl Table {
    fn new(
        draft: &mut Draft,
        block: Option<usize>,
        name: &'static str,
        [columns, rows]: [u64; 2],
        goal: Goal,
    ) -> Result<Self, PlanRefusal> {
        let width = columns / BLOCK;
        let part = Part::Weights;
        let used = product(&[rows, width, BYTES]);
        let used = used.map_err(|over| over.of(full_name(block, name), part.setting()))?;
        let row = draft.buffer(part, block, name, used, STEP)?;
        Ok(Self { name, rows, width, goal, row })
    }

    /// The values that it takes.
    pub fn columns(&self) -> u64 {
        self.width * BLOCK
    }
}

/// The table of the tokens, which also gives the scores.
pub fn head(draft: &mut Draft, figures: &Figures) -> Result<Table, PlanRefusal> {
    Table::new(draft, None, "head", [figures.embedding, figures.vocabulary], Goal::Scores)
}

/// The tables of a block. One buffer holds those that a row goes through together.
#[derive(Debug, Clone, Copy)]
pub struct Tables {
    /// The block.
    pub block: usize,
    /// The queries, the keys and the values.
    pub qkv: Table,
    /// The output of the attention.
    pub out: Table,
    /// The two halves of the feed-forward layer.
    pub gate_up: Table,
    /// Its way back.
    pub down: Table,
}

impl Tables {
    /// The tables of block `block`.
    pub fn new(draft: &mut Draft, figures: &Figures, block: usize) -> Result<Self, PlanRefusal> {
        let (wide, inside) = (figures.embedding, figures.feed_forward);
        let mut table = |name, sizes, goal| Table::new(draft, Some(block), name, sizes, goal);
        Ok(Self {
            block,
            qkv: table("qkv", [wide, figures.projected()], Goal::Projected)?,
            out: table("out", [figures.queries(), wide], Goal::Hidden)?,
            gate_up: table("gateUp", [wide, 2 * inside], Goal::Gated)?,
            down: table("down", [inside, wide], Goal::Hidden)?,
        })
    }
}
