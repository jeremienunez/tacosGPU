//! The closed pages of a text, read without decoding a row.
use super::exact::wide;
use super::mix::KvMix;
use super::page::{KvPage, PAGE};
use crate::Error;

/// How many sums of 64 bits are held at once.
const LANE: usize = 32;

/// The closed pages of one head, its keys or its values, in the order of the text.
///
/// A row is `back(scale * level) + mean`, so its product with a query is the scale times the
/// product of its levels with the turned query, plus that of the query with the mean.
#[derive(Debug, Clone, Copy)]
pub struct ClosedPages<'w> {
    pub(super) page: KvPage,
    pub(super) words: &'w [u32],
    pub(super) stride: usize,
}

impl<'w> ClosedPages<'w> {
    /// A page starts every `stride` words, the first at the start of `words`; the last one may
    /// end them. Words that cut a page are refused (`InvalidLength`).
    pub fn new(page: KvPage, words: &'w [u32], stride: usize) -> Result<Self, Error> {
        let whole = |words: &[u32]| words.len() >= page.words();
        if stride < page.words() || !words.chunks(stride).all(whole) {
            return Err(Error::InvalidLength);
        }
        Ok(Self { page, words, stride })
    }

    /// How many tokens these pages hold.
    pub fn tokens(&self) -> usize {
        self.pages().len() * PAGE
    }

    fn pages(&self) -> core::slice::Chunks<'w, u32> {
        self.words.chunks(self.stride)
    }

    /// The product of `query` and of each row, one for each token; `turned` is the query that
    /// `KvMix::turn` turned. The first `skipped` scores are left: these rows are read elsewhere.
    pub fn scores(&self, skipped: usize, query: &[f32], turned: &[f32], scores: &mut [f32]) {
        for (index, (words, scores)) in self.pages().zip(scores.chunks_mut(PAGE)).enumerate() {
            let shift = wide(self.page.mean(words).zip(query.iter().copied()));
            let first = skipped.saturating_sub(index * PAGE);
            for (token, score) in scores.iter_mut().enumerate().skip(first) {
                let levels = (0..turned.len()).map(|at| self.page.level(words, token, at));
                let along = wide(levels.zip(turned.iter().copied()));
                *score = (f64::from(self.page.scale(words, token)) * along + shift) as f32;
            }
        }
    }

    /// Each row times its share, added together in `mixed`. The levels are added first and
    /// brought back once. `line` is borrowed, one row of the head. The first `skipped` shares
    /// are not read.
    pub fn gather(
        &self,
        skipped: usize,
        shares: &[f32],
        mix: &dyn KvMix,
        line: &mut [f32],
        mixed: &mut [f32],
    ) {
        let own = |index: usize| skipped.saturating_sub(index * PAGE);
        line.fill(0.0);
        summed(line, |first, sums| {
            for (index, (words, shares)) in self.pages().zip(shares.chunks(PAGE)).enumerate() {
                for (token, share) in shares.iter().enumerate().skip(own(index)) {
                    let weight = share * self.page.scale(words, token);
                    for (at, sum) in sums.iter_mut().enumerate() {
                        *sum += f64::from(weight * self.page.level(words, token, first + at));
                    }
                }
            }
        });
        mix.back(line, mixed);
        summed(mixed, |first, sums| {
            for (index, (words, shares)) in self.pages().zip(shares.chunks(PAGE)).enumerate() {
                let parts = shares.iter().skip(own(index)).copied().map(f64::from);
                let share = parts.fold(0.0, |sum, part| sum + part);
                for (sum, mean) in sums.iter_mut().zip(self.page.mean(words).skip(first)) {
                    *sum += share * f64::from(mean);
                }
            }
        });
    }
}

/// Add to each result what `add` puts in its sum, which is rounded once: `add` receives the
/// place of the first of a few results, and their sums.
fn summed(results: &mut [f32], add: impl Fn(usize, &mut [f64])) {
    for (lane, results) in results.chunks_mut(LANE).enumerate() {
        let mut sums = [0.0_f64; LANE];
        for (sum, result) in sums.iter_mut().zip(&*results) {
            *sum = f64::from(*result);
        }
        add(lane * LANE, &mut sums[..results.len()]);
        for (result, sum) in results.iter_mut().zip(sums) {
            *result = sum as f32;
        }
    }
}
