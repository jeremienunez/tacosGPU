//! A ternary table multiplied by a row of 8-bit activations.
use super::{spread, Binding, Constant, Entry, Kernel, Misfit, Row, Table, WORD};

const LANES: u64 = 128;

/// One value for each row of a ternary table.
pub struct Product {
    /// The activations, packed.
    pub packed: Row,
    /// The table.
    pub table: Table,
    /// The row that receives the values.
    pub into: Row,
    /// Whether they are added to that row, or take its place.
    pub add: bool,
    /// The lanes that share one row of the table.
    pub sharing: u64,
}

impl Product {
    /// As many lanes as may share one row: few of them, and a group computes more rows.
    pub const SHARING: [u64; 2] = [4, 16];

    /// The rows of the table that one group computes.
    pub fn rows_of_a_group(&self) -> u64 {
        LANES / self.sharing
    }
}

impl Kernel for Product {
    fn entry(&self) -> Entry {
        shader!("product").entry("product")
    }

    fn name(&self) -> String {
        let added = if self.add { "+" } else { "" };
        format!("product:{}x{}{added}", self.table.columns, self.table.rows)
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn memory(&self) -> u64 {
        LANES * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        vec![
            ("COLUMNS", Constant::Count(self.table.columns)),
            ("ROWS", Constant::Count(self.table.rows)),
            ("ADD", Constant::Count(u64::from(self.add))),
            ("SHARING", Constant::Count(self.sharing)),
        ]
    }

    /// A table with more groups than one axis takes is spread over two. The shader counts a
    /// group along both, and leaves those past the last row.
    fn groups(&self, most: u64) -> [u64; 2] {
        spread(self.table.rows.div_ceil(self.rows_of_a_group()), most)
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.packed),
            Binding::read(1, self.table.signs),
            Binding::read(2, self.table.scales),
            Binding::write(3, self.into),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        self.table.check()
    }
}
