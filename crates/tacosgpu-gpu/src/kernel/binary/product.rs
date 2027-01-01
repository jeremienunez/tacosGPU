//! A binary table multiplied by a row.
use super::{Form, Table};
use crate::kernel::{Binding, Constant, Entry, Kernel, Misfit, Row, WORD};

const LANES: u64 = 64;
/// The rows of a table that the same lanes compute.
const PAIR: u64 = 2;
/// The groups go along one axis up to this many, then by lines of 256.
const AXIS: u64 = 512;
const LINE: u64 = 256;

/// What becomes of the values of a product.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// They take the place of what the row held.
    Written = 0,
    /// They are added to it.
    Added = 1,
    /// The first half opens the second one: the row receives half as many values.
    Gated = 2,
}

/// One value for each row of a binary table.
pub struct Product {
    /// The form of what the table takes.
    pub form: Form,
    /// The row, in that form.
    pub ready: Row,
    /// The table.
    pub table: Table,
    /// The row that receives the values.
    pub into: Row,
    /// What becomes of them.
    pub goal: Goal,
    /// The lanes that share one row of the table.
    pub lanes: u64,
}

impl Product {
    /// As many lanes as may share one row.
    pub const LANES: [u64; 2] = [4, 16];
}

impl Kernel for Product {
    fn entry(&self) -> Entry {
        let name = match self.form {
            Form::Planes => "product",
            Form::Sums => "product_of_sums",
        };
        Entry { file: "binary/product", name }
    }

    fn name(&self) -> String {
        let goal = match self.goal {
            Goal::Written => "",
            Goal::Added => "+",
            Goal::Gated => ":gated",
        };
        format!("product:{}x{}{goal}", self.table.columns, self.table.rows)
    }

    fn lanes(&self) -> u64 {
        LANES
    }

    fn memory(&self) -> u64 {
        PAIR * LANES * WORD
    }

    fn constants(&self) -> Vec<(&'static str, Constant)> {
        vec![
            ("ROWS", Constant::Count(self.table.rows)),
            ("WIDTH", Constant::Count(self.table.columns / Table::BLOCK)),
            ("MODE", Constant::Count(self.goal as u64)),
            ("LANES", Constant::Count(self.lanes)),
        ]
    }

    fn groups(&self, _: u64) -> [u64; 2] {
        let count = (self.table.rows * self.lanes).div_ceil(PAIR * LANES);
        if count > AXIS {
            [LINE, count.div_ceil(LINE)]
        } else {
            [count, 1]
        }
    }

    fn bindings(&self) -> Vec<Binding> {
        vec![
            Binding::read(0, self.ready),
            Binding::read(1, self.table.held),
            Binding::write(2, self.into),
        ]
    }

    fn check(&self) -> Result<(), Misfit> {
        self.table.check()
    }
}
