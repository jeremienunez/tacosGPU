//! Greedy decoding on a borrowed model. The cache and state belong to
//! one session. Only the working row and scores can serve the next one.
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

impl<'s, 'a, 'i> Greedy<'s, 'a, 'i> {
    /// Read all of a nonempty prompt, including any earlier end markers.
    /// The limit counts only new tokens. Supply the end ID of this model.
    ///
    /// The cache row fixes the context. The state has one embedding's
    /// width. Lend the full block working row for this context, now and
    /// at each step. A bad length, a prompt past context, or a bad token
    /// is refused before prefill. Discard the rows on arithmetic failure.
    pub fn new(
        weights: &'s ModelWeights<'a, 'i>,
        prompt: &[u32],
        eos: u32,
        limit: usize,
        row: &'s mut [f32],
        state: &'s mut [f32],
        working: &mut [f32],
    ) -> Result<Self, Error> {
        Self::new_with(weights, prompt, eos, limit, (row, state, working), &mut Scalar)
    }

    /// As [Self::new], with the cache, state and working rows grouped in
    /// that order. Use the same strategy for [Self::step_with].
    pub fn new_with(
        weights: &'s ModelWeights<'a, 'i>,
        prompt: &[u32],
        eos: u32,
        limit: usize,
        rows: (&'s mut [f32], &'s mut [f32], &mut [f32]),
        projection: &mut impl Projection<'a>,
    ) -> Result<Self, Error> {
        Self::new_interruptible(weights, prompt, eos, limit, rows, projection, || false)
    }

    /// Check for cancellation before each prompt token, after validating
    /// the complete prompt. A subsequent call starts with an empty cache.
    pub fn new_interruptible(
        weights: &'s ModelWeights<'a, 'i>,
        prompt: &[u32],
        eos: u32,
        limit: usize,
        rows: (&'s mut [f32], &'s mut [f32], &mut [f32]),
        projection: &mut impl Projection<'a>,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Self, Error> {
        let (row, state, working) = rows;
        let config = weights.configuration();
        let shape = config.shape();
        let mut cache = KvCache::new(&config, row)?;
        let context = cache.context();
        if prompt.is_empty()
            || state.len() != shape.embedding
            || working.len() < config.block_working_len(context)?
        {
            return Err(Error::InvalidLength);
        }
        if prompt.len() > context {
            return Err(Error::ContextFull { context });
        }
        let outside = |id: u32| id as u64 >= shape.vocabulary as u64;
        if outside(eos) || prompt.iter().copied().any(outside) {
            return Err(Error::RowOutOfRange);
        }
        for &token in prompt {
            if cancelled() {
                return Err(Error::Cancelled);
            }
            weights.advance_with(token, &mut cache, state, working, projection)?;
        }
        Ok(Self { weights, cache, state, eos, left: limit, terminal: None })
    }

    /// Go on with a text whose tokens `cache` holds, `state` being what the last of them left,
    /// for `limit` tokens more. Nothing is computed.
    ///
    /// Refused: a cache of another model or without a token, or a state of another width
    /// (`InvalidLength`), and an end that is not in the vocabulary (`RowOutOfRange`).
    pub fn resume(
        weights: &'s ModelWeights<'a, 'i>,
        eos: u32,
        limit: usize,
        cache: KvCache<'s>,
        state: &'s mut [f32],
    ) -> Result<Self, Error> {
        let config = weights.configuration();
        let shape = config.shape();
        if !cache.fits(shape.blocks, config.attention().key_len())
            || cache.tokens() == 0
            || state.len() != shape.embedding
        {
            return Err(Error::InvalidLength);
        }
        if eos as u64 >= shape.vocabulary as u64 {
            return Err(Error::RowOutOfRange);
        }
        Ok(Self { weights, cache, state, eos, left: limit, terminal: None })
    }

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
