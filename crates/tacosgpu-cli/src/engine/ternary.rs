//! The ternary tables of a hybrid model, multiplied by the caller and by
//! helpers that live as long as one request.
//!
//! A table is cut in groups of rows, one for each thread. Each row is the
//! reference product, `Ptq1Matrix::gemv_f32`, whoever computes it: the scores
//! and the tokens are the same bits at every thread count.
use super::jobs::{Port, Rows};
use crate::Result;
use std::thread;
use tacosgpu_core::{Error, Ptq1Matrix, TableProduct};

/// The stack of a helper, in bytes: its rows are not on it.
const HELPER_STACK: usize = 1 << 18;

/// The product of a request: the caller, and the helpers that started.
pub struct Ternary<'a> {
    ports: Vec<Port<Ptq1Matrix<'a>>>,
}

impl Ternary<'_> {
    /// The threads that share a table, the caller included.
    pub fn threads(&self) -> usize {
        self.ports.len() + 1
    }
}

impl<'a> TableProduct<'a> for Ternary<'a> {
    /// A table of fewer rows than threads is not shared. Lengths and values
    /// are refused as the reference product refuses them, before a row is
    /// written.
    fn product(
        &mut self,
        table: Ptq1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> std::result::Result<(), Error> {
        let count = self.threads();
        if count == 1 || table.rows() < count {
            return table.gemv_f32(input, output);
        }
        if input.len() != table.cols() || output.len() != table.rows() {
            return Err(Error::InvalidLength);
        }
        let mut offset = 0;
        for (place, port) in self.ports.iter_mut().enumerate() {
            let rows = (output.len() - offset) / (count - place);
            port.send(table.stripe(offset, rows)?, input)?;
            offset += rows;
        }
        let (prefix, local) = output.split_at_mut(offset);
        let mut result = table.stripe(offset, local.len())?.gemv_f32(input, local);
        let mut cursor = 0;
        // Every job comes back, even after a failure.
        for port in &mut self.ports {
            result = result.and(port.receive(prefix, &mut cursor));
        }
        result
    }
}

/// Start `threads - 1` helpers, each with rows of its own, give the product to
/// `run`, then stop and join every helper.
///
/// A helper that cannot start is not waited for: the request runs on the
/// threads that did, with the same result. `Ternary::threads` says how many.
pub fn with_ternary<'a, T>(
    threads: usize,
    mut allocate: impl FnMut() -> Result<Rows>,
    run: impl FnOnce(&mut Ternary<'a>) -> Result<T>,
) -> Result<T> {
    thread::scope(|scope| {
        let mut product = Ternary { ports: Vec::new() };
        product.ports.try_reserve_exact(threads.saturating_sub(1)).map_err(|_| "cannot start")?;
        let mut helpers = Vec::new();
        for _ in 1..threads {
            let Ok(rows) = allocate() else { break };
            let (port, worker) = Port::new(rows);
            let builder = thread::Builder::new().stack_size(HELPER_STACK);
            let Ok(helper) = builder.spawn_scoped(scope, worker) else { break };
            product.ports.push(port);
            helpers.push(helper);
        }
        let result = run(&mut product);
        // A closed port ends its helper: none outlives the request.
        drop(product);
        // Every helper is joined, also after one of them failed.
        let mut joined = true;
        for helper in helpers {
            joined &= helper.join().is_ok();
        }
        if !joined {
            return Err("projection helper failed");
        }
        result
    })
}
