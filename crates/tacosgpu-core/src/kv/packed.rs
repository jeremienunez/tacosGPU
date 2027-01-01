//! Keys and values in 16 bits, two numbers in a word.
use super::block::{KvBlock, KvSeen};
use super::exact::{dot, wide};
use super::words::{half_at, put_half};
use crate::operators::all_finite;
use crate::Error;

/// Rows of keys, one for each token, then as many rows of values, `row` numbers each.
#[derive(Clone, Copy)]
pub(super) struct HalfRows<'w> {
    pub words: &'w [u32],
    pub row: usize,
}

impl HalfRows<'_> {
    /// Where the values start, counted in numbers: each half of the words holds as many.
    fn values(&self) -> usize {
        self.words.len()
    }

    /// The product of `query` and of the key of each of the first tokens, one for each score.
    pub fn scores(&self, head: usize, query: &[f32], scores: &mut [f32]) {
        for (token, score) in scores.iter_mut().enumerate() {
            let start = token * self.row + head * query.len();
            let key = (start..start + query.len()).map(|at| half_at(self.words, at));
            *score = dot(key.zip(query.iter().copied()));
        }
    }

    /// The number at place `at` of the values of each of the first tokens, times its share,
    /// added together.
    pub fn gathered(&self, at: usize, shares: &[f32]) -> f64 {
        let column = (self.values() + at..).step_by(self.row).map(|at| half_at(self.words, at));
        // The shares come first: they say how many numbers are read.
        wide(shares.iter().copied().zip(column))
    }
}

/// Store the token whose keys, then values, are in `desk`, at place `token` of such rows.
pub(super) fn keep(desk: &[f32], words: &mut [u32], token: usize) -> Result<(), Error> {
    // Rounded, an infinite number would pass for the largest finite one.
    if !all_finite(desk) {
        return Err(Error::NonFiniteInput);
    }
    let (key, value) = desk.split_at(desk.len() / 2);
    let own = token * key.len();
    for (start, row) in [(own, key), (words.len() + own, value)] {
        for (place, &number) in row.iter().enumerate() {
            put_half(words, start + place, number);
        }
    }
    Ok(())
}

/// What one block keeps of a text: the keys of every token of the context, then their values.
pub(super) struct HalfBlock<'r> {
    pub words: &'r mut [u32],
    /// The keys, then the values, of the token that joins, until they are rounded.
    pub desk: &'r mut [f32],
    /// How many tokens are seen, the one that joins among them.
    pub seen: usize,
    pub row: usize,
}

impl HalfBlock<'_> {
    fn rows(&self) -> HalfRows<'_> {
        HalfRows { words: self.words, row: self.row }
    }
}

impl KvSeen for HalfBlock<'_> {
    fn tokens(&self) -> usize {
        self.seen
    }

    fn is_finite(&self) -> bool {
        true // `keep` refused the others.
    }

    fn scores(&mut self, head: usize, query: &[f32], scores: &mut [f32]) {
        self.rows().scores(head, query, scores);
    }

    fn gather(&mut self, head: usize, shares: &[f32], mixed: &mut [f32]) {
        let start = head * mixed.len();
        for (index, result) in mixed.iter_mut().enumerate() {
            *result = self.rows().gathered(start + index, shares) as f32;
        }
    }
}

impl KvBlock for HalfBlock<'_> {
    fn entering(&mut self) -> (&mut [f32], &mut [f32]) {
        self.desk.split_at_mut(self.row)
    }

    fn keep(&mut self) -> Result<(), Error> {
        keep(self.desk, self.words, self.seen - 1)
    }
}
