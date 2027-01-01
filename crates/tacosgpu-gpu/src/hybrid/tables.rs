//! How a row reaches the ternary tables of a hybrid. This file alone picks the kernels that
//! turn a row, round it and multiply a table.
use super::common::Common;
use crate::kernel::{Norm, Pack, Product, Row, Steps, Table, Turn, Way, WORD};
use crate::plan::sizes::{product, Overflow};
use crate::plan::{full_name, Draft, Part, PlanRefusal};
use crate::weights::TERNARY;
use tacosgpu_core::{fold_f32, Rotation};

/// A ternary table of the file: its two planes of signs, then its scales.
pub fn table(
    draft: &mut Draft,
    block: Option<usize>,
    name: &str,
    [columns, rows]: [u64; 2],
) -> Result<Table, PlanRefusal> {
    let past = |over: Overflow| over.of(full_name(block, name), Part::Weights.setting());
    let values = product(&[columns, rows]).map_err(past)?;
    let mut spots = Vec::new();
    let mut plane = |kind: &str, bytes: u64| {
        let used = product(&[values / Table::BLOCK, bytes]).map_err(past)?;
        let row = draft.buffer(Part::Weights, block, format!("{name}:{kind}"), used, WORD)?;
        spots.push(draft.spot(row));
        Ok::<_, PlanRefusal>(row)
    };
    let (signs, scales) = (plane("signs", Table::SIGNS)?, plane("scales", Table::SCALE)?);
    draft.land(block, name, (&TERNARY, values), spots);
    Ok(Table { columns, rows, signs, scales })
}

/// The signs that turn the rows of one width.
pub fn signs(draft: &mut Draft, rotation: Rotation<'_>, width: u64) -> Result<Row, PlanRefusal> {
    draft.made(&format!("rotation:{width}"), width, || {
        // A group of one value makes no sum: a row of ones comes back as its signs.
        let mut ones = vec![1.0; width as usize];
        let signs = rotation.signs(ones.len());
        fold_f32(&mut ones, signs, 1).expect("whole groups, and one sign for each value");
        ones
    })
}

/// The way of the rows of one width to the tables that read them: turned, then rounded.
#[derive(Debug, Clone, Copy)]
pub struct Ready {
    signs: Row,
    turned: Row,
    packed: Row,
    text: Row,
    block: u64,
}

impl Ready {
    /// The way of the rows of `width` values.
    pub fn new(draft: &mut Draft, common: &Common, width: u64) -> Result<Self, PlanRefusal> {
        Ok(Self {
            signs: signs(draft, common.rotation, width)?,
            turned: draft.shared(Part::Working, "turned", &[width])?,
            packed: draft.shared(Part::Working, "packed", &[Pack::words(width)])?,
            text: common.text,
            block: common.figures.fold,
        })
    }

    /// Make `row` ready for the tables.
    pub fn take(&self, row: Row) -> Steps {
        let Self { signs, turned, packed, text, block } = *self;
        vec![
            Turn { way: Way::Fold, row, signs, into: turned, block }.into(),
            Pack { row: turned, into: packed, text }.into(),
        ]
    }

    /// What `table` gives for the row that is ready.
    pub fn product(&self, table: Table, into: Row) -> Product {
        Product { packed: self.packed, table, into, add: false }
    }

    /// The same, added to what `to` holds.
    pub fn added(&self, table: Table, to: Row) -> Product {
        Product { packed: self.packed, table, into: to, add: true }
    }
}

/// The way into a stage: the row of the token, normalized, then ready for its tables.
#[derive(Debug, Clone, Copy)]
pub struct Enter {
    gain: Row,
    hidden: Row,
    normed: Row,
    epsilon: f32,
    /// The way of the rows that are as wide as the model.
    pub ready: Ready,
}

impl Enter {
    /// The way through the gains `name` of a block, or of the model.
    pub fn new(
        draft: &mut Draft,
        common: &Common,
        block: Option<usize>,
        name: &str,
    ) -> Result<Self, PlanRefusal> {
        let Common { figures, hidden, normed, .. } = *common;
        Ok(Self {
            gain: draft.weight(block, name, &[figures.embedding])?,
            hidden,
            normed,
            epsilon: figures.epsilon,
            ready: Ready::new(draft, common, figures.embedding)?,
        })
    }

    /// Its kernels.
    pub fn steps(&self) -> Steps {
        let Self { gain, hidden, normed, epsilon, ready } = *self;
        let norm = Norm { row: hidden, gain, into: normed, epsilon, text: ready.text };
        let mut steps: Steps = vec![norm.into()];
        steps.extend(ready.take(normed));
        steps
    }
}
