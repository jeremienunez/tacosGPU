//! The exact format: keys and values in 32 bits, one row for each token.
use super::block::{KvBlock, KvSeen};
use crate::operators::all_finite;
use crate::Error;

/// 32-bit products added in order in a 64-bit sum.
pub(super) fn wide(pairs: impl Iterator<Item = (f32, f32)>) -> f64 {
    let mut sum = 0.0_f64;
    for (x, y) in pairs {
        sum += f64::from(x * y);
    }
    sum
}

/// The same rounded once to 32 bits: the scalar product of the reference runtime.
pub(super) fn dot(pairs: impl Iterator<Item = (f32, f32)>) -> f32 {
    wide(pairs) as f32
}

/// The rows of the tokens that one token sees, `row` values each.
pub(crate) struct ExactRows<'r> {
    pub keys: &'r [f32],
    pub values: &'r [f32],
    pub row: usize,
}

impl KvSeen for ExactRows<'_> {
    fn tokens(&self) -> usize {
        self.keys.len() / self.row
    }

    fn is_finite(&self) -> bool {
        all_finite(self.keys) && all_finite(self.values)
    }

    fn scores(&mut self, head: usize, query: &[f32], scores: &mut [f32]) {
        let start = head * query.len();
        for (score, row) in scores.iter_mut().zip(self.keys.chunks_exact(self.row)) {
            let key = &row[start..start + query.len()];
            *score = dot(key.iter().copied().zip(query.iter().copied()));
        }
    }

    fn gather(&mut self, head: usize, shares: &[f32], mixed: &mut [f32]) {
        let start = head * mixed.len();
        for (index, result) in mixed.iter_mut().enumerate() {
            // The same value of the head, in each token.
            let column = self.values.iter().skip(start + index).step_by(self.row).copied();
            *result = dot(column.zip(shares.iter().copied()));
        }
    }
}

/// The same rows while the last token joins them: it is computed in its own place.
pub(crate) struct ExactBlock<'r> {
    pub keys: &'r mut [f32],
    pub values: &'r mut [f32],
    pub row: usize,
}

impl ExactBlock<'_> {
    fn rows(&self) -> ExactRows<'_> {
        ExactRows { keys: self.keys, values: self.values, row: self.row }
    }
}

impl KvSeen for ExactBlock<'_> {
    fn tokens(&self) -> usize {
        self.rows().tokens()
    }

    fn is_finite(&self) -> bool {
        self.rows().is_finite()
    }

    fn scores(&mut self, head: usize, query: &[f32], scores: &mut [f32]) {
        self.rows().scores(head, query, scores);
    }

    fn gather(&mut self, head: usize, shares: &[f32], mixed: &mut [f32]) {
        self.rows().gather(head, shares, mixed);
    }
}

impl KvBlock for ExactBlock<'_> {
    fn entering(&mut self) -> (&mut [f32], &mut [f32]) {
        let last = self.keys.len() - self.row;
        (&mut self.keys[last..], &mut self.values[last..])
    }

    fn keep(&mut self) -> Result<(), Error> {
        Ok(())
    }
}
