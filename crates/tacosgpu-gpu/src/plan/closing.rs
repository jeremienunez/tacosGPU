//! The pages that close, for a model whose keys and values are kept by pages.
use super::token::develop;
use super::{Call, Plan};

impl Plan {
    /// The places that close together, for a model that closes its pages: those of one step of
    /// its keys and values.
    pub fn page(&self) -> Option<u64> {
        (!self.work.closing.is_empty()).then_some(self.places.step)
    }

    /// What closes the page that the text has just filled, in every block that keeps one. As for
    /// `token`, `pieces` says how many pieces of a block hold the text.
    pub fn closing(&self, pieces: impl Fn(usize) -> usize) -> Vec<Call> {
        let mut calls = Vec::new();
        for step in &self.work.closing {
            develop(step, &pieces, &mut calls);
        }
        calls
    }
}
