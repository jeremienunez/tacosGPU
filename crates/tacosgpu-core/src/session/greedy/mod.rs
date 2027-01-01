//! Greedy decoding on a borrowed model. The cache and state belong to
//! one session. Only the working row and scores can serve the next one.
//!
//! `open` reads the prompt, or takes a text back. Here are the steps.
mod open;

use super::choice::{greedy_token, GenerationStep};
use crate::block::projection::Scalar;
use crate::{Error, KvCache, ModelWeights, Projection};

/// One stream of generated IDs. There is no global state or allocation.
/// Each stream borrows the same weights and its own cache row and state.
pub struct Greedy<'s, 'a, 'i> {
    weights: &'s ModelWeights<'a, 'i>,
    cache: KvCache<'s>,
    state: &'s mut [f32],
    eos: u32,
    left: usize,
    terminal: Option<Result<GenerationStep, Error>>,
}

impl<'a> Greedy<'_, 'a, '_> {
    /// The prompt and all emitted tokens have contributed to this cache.
    pub fn cache(&self) -> &KvCache<'_> {
        &self.cache
    }

    /// Score the latest state, then feed the winning token back through
    /// the model before returning it. No token is buffered for later.
    ///
    /// The quota wins before scoring. EOS then wins even in a full cache.
    /// Supply one score per vocabulary entry. Wrong lengths can be retried
    /// with the right rows. Arithmetic failures and stops are terminal:
    /// another call returns the same result without touching either row.
    pub fn step(
        &mut self,
        working: &mut [f32],
        scores: &mut [f32],
    ) -> Result<GenerationStep, Error> {
        self.step_with(working, scores, &mut Scalar)
    }

    /// As [Self::step], with a caller-provided strategy for every Q1
    /// projection, including the output head, until a terminal result.
    pub fn step_with(
        &mut self,
        working: &mut [f32],
        scores: &mut [f32],
        projection: &mut impl Projection<'a>,
    ) -> Result<GenerationStep, Error> {
        self.step_interruptible(working, scores, projection, || false)
    }

    /// A stop already reached wins. Otherwise cancellation before scoring
    /// is terminal and does not change any visible token.
    pub fn step_interruptible(
        &mut self,
        working: &mut [f32],
        scores: &mut [f32],
        projection: &mut impl Projection<'a>,
        cancelled: impl FnOnce() -> bool,
    ) -> Result<GenerationStep, Error> {
        if let Some(result) = self.terminal {
            return result;
        }
        if self.left == 0 {
            return Ok(GenerationStep::Limit);
        }
        if cancelled() {
            self.terminal = Some(Err(Error::Cancelled));
            return Err(Error::Cancelled);
        }
        let config = self.weights.configuration();
        if working.len() < config.block_working_len(self.cache.context())?
            || scores.len() != config.shape().vocabulary
        {
            return Err(Error::InvalidLength);
        }
        let result = self.choose(working, scores, projection);
        if !matches!(result, Ok(GenerationStep::Token(_))) {
            self.terminal = Some(result);
        }
        result
    }

    fn choose(
        &mut self,
        working: &mut [f32],
        scores: &mut [f32],
        projection: &mut impl Projection<'a>,
    ) -> Result<GenerationStep, Error> {
        self.weights.write_scores_with(self.state, working, scores, projection)?;
        let token = greedy_token(scores)?;
        if token == self.eos {
            return Ok(GenerationStep::Eos);
        }
        if self.cache.tokens() == self.cache.context() {
            return Ok(GenerationStep::ContextFull);
        }
        self.weights.advance_with(token, &mut self.cache, self.state, working, projection)?;
        self.left -= 1;
        Ok(GenerationStep::Token(token))
    }
}
