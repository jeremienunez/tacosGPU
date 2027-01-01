//! The work of a token, part by part.
use super::given::{Common, Given};
use super::kernels::Kernels;
use super::tables::{Table, Tables};
use crate::kernel::{Attention, Step, Steps};
use crate::plan::Stage;

/// A table, and what the kernels are given while it is bound.
struct Bound {
    table: Table,
    given: Given,
}

impl Bound {
    fn new(table: Table, given: Given) -> Self {
        Self { table, given }
    }
}

/// The row of the token.
pub struct Start {
    kernels: Kernels,
    given: Given,
}

impl Start {
    /// From the table of the tokens.
    pub fn new(kernels: Kernels, head: Table, common: &Common) -> Self {
        Self { kernels, given: common.end(&head) }
    }
}

impl Stage for Start {
    fn steps(&self) -> Steps {
        vec![self.kernels.embed(self.given).into()]
    }
}

/// A block: attention, then a feed-forward layer.
pub struct Block {
    kernels: Kernels,
    qkv: Bound,
    out: Bound,
    gate_up: Bound,
    down: Bound,
}

impl Block {
    /// The block of these tables.
    pub fn new(kernels: Kernels, tables: Tables, common: &Common) -> Self {
        let bound = |table: Table| Bound::new(table, common.block(tables.block, &table));
        Self {
            kernels,
            qkv: bound(tables.qkv),
            out: bound(tables.out),
            gate_up: bound(tables.gate_up),
            down: bound(tables.down),
        }
    }
}

impl Stage for Block {
    fn steps(&self) -> Steps {
        let Self { kernels, qkv, out, gate_up, down } = self;
        let pack = |given: Given, table: &Table| kernels.pack(given, table.columns()).into();
        let Attention { whole, score, share, mix } = kernels.attention(qkv.given);
        vec![
            kernels.attention_norm(qkv.given).into(),
            pack(qkv.given, &qkv.table),
            kernels.product(qkv.given, &qkv.table).into(),
            kernels.rotate(qkv.given).into(),
            Step::attention(whole, score, share, mix),
            // The table that stays bound is the one before: a row is packed for the next one.
            pack(qkv.given, &out.table),
            kernels.product(out.given, &out.table).into(),
            kernels.feed_forward_norm(gate_up.given).into(),
            pack(gate_up.given, &gate_up.table),
            kernels.product(gate_up.given, &gate_up.table).into(),
            pack(gate_up.given, &down.table),
            kernels.product(down.given, &down.table).into(),
        ]
    }
}

/// The score of every token, then the highest one.
pub struct Choice {
    kernels: Kernels,
    head: Bound,
}

impl Choice {
    /// From the table of the tokens.
    pub fn new(kernels: Kernels, head: Table, common: &Common) -> Self {
        Self { kernels, head: Bound::new(head, common.end(&head)) }
    }
}

impl Stage for Choice {
    fn steps(&self) -> Steps {
        let (kernels, Bound { table, given }) = (&self.kernels, &self.head);
        vec![
            kernels.attention_norm(*given).into(),
            kernels.pack(*given, table.columns()).into(),
            kernels.product(*given, table).into(),
            kernels.shortlist(*given).into(),
            kernels.choose(*given).into(),
        ]
    }
}

/// On to the next token, which is known: nothing is chosen.
pub struct Skip {
    kernels: Kernels,
    given: Given,
}

impl Skip {
    /// After the last block of a token whose scores nobody needs.
    pub fn new(kernels: Kernels, head: Table, common: &Common) -> Self {
        Self { kernels, given: common.end(&head) }
    }
}

impl Stage for Skip {
    fn steps(&self) -> Steps {
        vec![self.kernels.advance(self.given).into()]
    }
}
