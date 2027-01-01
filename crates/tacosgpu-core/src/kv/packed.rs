//! Keys and values in 16 bits, two numbers in a word.
use super::block::{KvBlock, KvSeen};
use super::exact::dot;
use super::half::Half;
use crate::operators::all_finite;
use crate::Error;

const BITS: usize = 16;

/// The number at place `at` of a row of words, in 32 bits.
fn opened(words: &[u32], at: usize) -> f32 {
    Half::stored(words[at / 2] >> (at % 2 * BITS)).value()
}

fn put(words: &mut [u32], at: usize, value: f32) {
    let shift = at % 2 * BITS;
    let word = &mut words[at / 2];
    *word = *word & !(u32::from(u16::MAX) << shift) | u32::from(Half::of(value).bits()) << shift;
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
    /// Where the values start, counted in numbers: each half of the words holds as many.
    fn values(&self) -> usize {
        self.words.len()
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
        for (token, score) in scores.iter_mut().enumerate() {
            let start = token * self.row + head * query.len();
            let key = (start..start + query.len()).map(|at| opened(self.words, at));
            *score = dot(key.zip(query.iter().copied()));
        }
    }

    fn gather(&mut self, head: usize, shares: &[f32], mixed: &mut [f32]) {
        let start = self.values() + head * mixed.len();
        for (index, result) in mixed.iter_mut().enumerate() {
            let column = (start + index..).step_by(self.row).map(|at| opened(self.words, at));
            // The shares come first: they say how many numbers are read.
            *result = dot(shares.iter().copied().zip(column));
        }
    }
}

impl KvBlock for HalfBlock<'_> {
    fn entering(&mut self) -> (&mut [f32], &mut [f32]) {
        self.desk.split_at_mut(self.row)
    }

    fn keep(&mut self) -> Result<(), Error> {
        // Rounded, an infinite number would pass for the largest finite one.
        if !all_finite(self.desk) {
            return Err(Error::NonFiniteInput);
        }
        let (key, value) = self.desk.split_at(self.row);
        let own = (self.seen - 1) * self.row;
        for (start, row) in [(own, key), (self.words.len() + own, value)] {
            for (place, &number) in row.iter().enumerate() {
                put(self.words, start + place, number);
            }
        }
        Ok(())
    }
}
