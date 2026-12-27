//! Native lab adapter. The caller computes the fourth stripe.
//! jobs.rs exchanges reusable input and result buffers with three helpers.
//! lifetime.rs owns launch, disconnect and join. tests.rs checks both modes.
extern crate std;

use super::Q1Matrix;
use crate::Error;
use core::cell::{Cell, RefCell};
use jobs::Pool;
use std::thread;

mod jobs;
mod lifetime;
#[cfg(test)]
mod tests;

pub use lifetime::with_workers;
use lifetime::{joined, launched};

const HELPERS: usize = 3;
const STACK: usize = 256 * 1024;
type Lab<T> = Result<T, &'static str>;

std::thread_local! {
    static POOL: RefCell<Option<Pool>> = const { RefCell::new(None) };
    static CALLS: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
    static WORKERS: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

pub fn counts() -> (usize, usize) {
    CALLS.get()
}

pub fn workers() -> (usize, usize) {
    WORKERS.get()
}

impl Q1Matrix<'_> {
    pub(crate) fn project_four(&self, x: &[f32], y: &mut [f32]) -> Result<(), Error> {
        if y.len() != self.rows || x.len() != self.cols {
            return Err(Error::InvalidLength);
        }
        let (blocks, head) = CALLS.get();
        CALLS.set(if self.rows == 151_669 { (blocks, head + 1) } else { (blocks + 1, head) });
        if self.rows <= HELPERS {
            return self.gemv_f32_panel4(x, y);
        }
        POOL.with_borrow_mut(|state| match state {
            Some(pool) => pool.project(self, x, y),
            None => self.scoped(x, y),
        })
    }

    fn stripe(&self, start: usize, rows: usize) -> Self {
        let bytes = &self.bytes[start * self.stride..(start + rows) * self.stride];
        Self { rows, bytes, ..*self }
    }

    // Same partition as the TG-008 four-row control, rightmost stripe last.
    fn scoped(&self, x: &[f32], y: &mut [f32]) -> Result<(), Error> {
        thread::scope(|scope| {
            let mut workers = [None, None, None];
            let mut left = y;
            let mut offset = 0;
            for (i, slot) in workers.iter_mut().enumerate() {
                let count = left.len() / (HELPERS + 1 - i);
                let (owned, rest) = left.split_at_mut(count);
                let matrix = self.stripe(offset, count);
                *slot = Some(
                    thread::Builder::new()
                        .stack_size(STACK)
                        .spawn_scoped(scope, move || matrix.gemv_f32_panel4(x, owned))
                        .expect("cannot start lab thread"),
                );
                launched();
                left = rest;
                offset += count;
            }
            let mut result = self.stripe(offset, left.len()).gemv_f32_panel4(x, left);
            for worker in workers.into_iter().flatten() {
                let answer = worker.join().expect("lab thread failed");
                joined();
                result = result.and(answer);
            }
            result
        })
    }
}
