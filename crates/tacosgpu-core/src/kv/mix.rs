//! The change of axes that a head goes through before its numbers are coded.
use super::exact::dot;
use crate::operators::all_finite;
use crate::Error;

/// What mixes the numbers of one head, keys or values, so that a code loses less of them. A page
/// asks for nothing else: where the mix comes from is not its concern.
pub trait KvMix: core::fmt::Debug {
    /// How many numbers a head has: the length of every row below.
    fn head(&self) -> usize;

    /// Write `row` in the axes of the codes.
    fn mix(&self, row: &[f32], mixed: &mut [f32]);

    /// Write in `row` what `mixed` is in the axes of the head.
    fn back(&self, mixed: &[f32], row: &mut [f32]);

    /// Turn a query so that its product with a mixed row is the product of the query with what
    /// `back` makes of that row.
    fn turn(&self, query: &[f32], turned: &mut [f32]);
}

/// A matrix and its inverse, calibrated for one head of one model.
#[derive(Debug, Clone, Copy)]
pub struct MatrixMix<'m> {
    head: usize,
    matrix: &'m [f32],
    inverse: &'m [f32],
}

impl<'m> MatrixMix<'m> {
    /// Both hold `head` rows of `head` numbers, one row after another. Refused: another length,
    /// or no number at all (`InvalidLength`); an infinite or NaN number (`NonFiniteInput`).
    /// That one is the inverse of the other is not checked.
    pub fn new(head: usize, matrix: &'m [f32], inverse: &'m [f32]) -> Result<Self, Error> {
        let length = head.checked_mul(head).filter(|&length| length != 0);
        if Some(matrix.len()) != length || Some(inverse.len()) != length {
            return Err(Error::InvalidLength);
        }
        if !all_finite(matrix) || !all_finite(inverse) {
            return Err(Error::NonFiniteInput);
        }
        Ok(Self { head, matrix, inverse })
    }
}

/// Each row of `matrix` times `from`.
fn rows_times(matrix: &[f32], from: &[f32], into: &mut [f32]) {
    for (result, row) in into.iter_mut().zip(matrix.chunks_exact(from.len())) {
        *result = dot(row.iter().copied().zip(from.iter().copied()));
    }
}

impl KvMix for MatrixMix<'_> {
    fn head(&self) -> usize {
        self.head
    }

    fn mix(&self, row: &[f32], mixed: &mut [f32]) {
        rows_times(self.matrix, row, mixed);
    }

    fn back(&self, mixed: &[f32], row: &mut [f32]) {
        rows_times(self.inverse, mixed, row);
    }

    fn turn(&self, query: &[f32], turned: &mut [f32]) {
        for (column, result) in turned.iter_mut().enumerate() {
            let column = self.inverse.iter().skip(column).step_by(self.head).copied();
            *result = dot(column.zip(query.iter().copied()));
        }
    }
}
