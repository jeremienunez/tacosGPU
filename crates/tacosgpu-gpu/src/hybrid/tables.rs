//! How a row reaches the ternary tables of a hybrid. This file alone picks the kernels that
//! turn a row, round it and multiply a table.
use super::common::Common;
use crate::kernel::batch::{BatchProduct, Follows, PackBytes};
use crate::kernel::{Kernel, Norm, Pack, Product, Row, Steps, Table, Turn, Way, WORD};
use crate::plan::sizes::{product, Overflow};
use crate::plan::{full_name, Batch, Draft, Part, PlanRefusal};
use crate::weights::TERNARY;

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

/// The signs that turn the rows of one width: `Hybrid::made` gives them.
pub fn signs(draft: &mut Draft, width: u64) -> Result<Row, PlanRefusal> {
    draft.made(&format!("rotation:{width}"), width)
}

/// The way of the rows of one width to the tables that read them: turned, then rounded.
#[derive(Debug, Clone, Copy)]
pub struct Ready {
    signs: Row,
    turned: Row,
    packed: Row,
    text: Row,
    block: u64,
    sharing: u64,
}

impl Ready {
    /// The way of the rows of `width` values.
    pub fn new(draft: &mut Draft, common: &Common, width: u64) -> Result<Self, PlanRefusal> {
        Ok(Self {
            signs: signs(draft, width)?,
            turned: draft.per_token("turned", &[width])?,
            packed: draft.per_token("packed", &[Pack::words(width)])?,
            text: common.text,
            block: common.figures.fold,
            sharing: common.choices.lanes,
        })
    }

    /// Make `row` ready for the tables.
    pub fn take(&self, row: Row) -> Steps {
        let (turn, pack) = self.way(row);
        vec![turn.into(), pack.into()]
    }

    /// The same for a batch, whose rows are rounded to signed bytes.
    pub fn take_together(&self, row: Row, batch: &Batch) -> Vec<Follows<Box<dyn Kernel>>> {
        let (turn, pack) = self.way(row);
        let bytes = PackBytes { one: pack, batch: batch.tokens };
        vec![Follows::lines(turn), Follows::lines(bytes)]
    }

    fn way(&self, row: Row) -> (Turn, Pack) {
        let Self { signs, turned, packed, text, block, .. } = *self;
        let turn = Turn { way: Way::Fold, row, signs, into: turned, block };
        (turn, Pack { row: turned, into: packed, text })
    }

    /// What `table` gives for the row that is ready.
    pub fn product(&self, table: Table, into: Row) -> Product {
        Product { packed: self.packed, table, into, add: false, sharing: self.sharing }
    }

    /// The same, added to what `to` holds.
    pub fn added(&self, table: Table, to: Row) -> Product {
        Product { packed: self.packed, table, into: to, add: true, sharing: self.sharing }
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
        let mut steps: Steps = vec![self.norm().into()];
        steps.extend(self.ready.take(self.normed));
        steps
    }

    /// Its computations for a batch.
    pub fn together(&self, batch: &Batch) -> Vec<Follows<Box<dyn Kernel>>> {
        let mut all = vec![Follows::lines(self.norm())];
        all.extend(self.ready.take_together(self.normed, batch));
        all
    }

    fn norm(&self) -> Norm {
        let Self { gain, hidden, normed, epsilon, ready } = *self;
        Norm { row: hidden, gain, into: normed, epsilon, text: ready.text }
    }
}

/// The product of a batch by one table: one call for each number of packets of its tokens.
pub fn packets(product: impl Fn() -> Product, batch: &Batch) -> Follows<Box<dyn Kernel>> {
    let most = batch.tokens.div_ceil(BatchProduct::TOKENS);
    let calls = (1..=most).map(|packets| {
        let tokens = batch.tokens.min(packets * BatchProduct::TOKENS);
        let one = product();
        let call = BatchProduct { one, count: batch.count, tokens, batch: batch.tokens };
        Box::new(call) as Box<dyn Kernel>
    });
    Follows::Packets(calls.collect())
}
