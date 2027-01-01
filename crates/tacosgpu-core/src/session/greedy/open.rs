//! Open a stream: read a prompt in an empty cache, or go on after the text of a full one.
use super::Greedy;
use crate::block::projection::Scalar;
use crate::{Error, KvCache, ModelWeights, Projection};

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
        cancelled: impl FnMut() -> bool,
    ) -> Result<Self, Error> {
        let (row, state, working) = rows;
        let cache = KvCache::new(&weights.configuration(), row)?;
        Self::in_cache(weights, prompt, eos, limit, (cache, state, working), projection, cancelled)
    }

    /// The same in an empty cache of the caller's, whatever its format.
    pub fn in_cache(
        weights: &'s ModelWeights<'a, 'i>,
        prompt: &[u32],
        eos: u32,
        limit: usize,
        rows: (KvCache<'s>, &'s mut [f32], &mut [f32]),
        projection: &mut impl Projection<'a>,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Self, Error> {
        let (mut cache, state, working) = rows;
        let config = weights.configuration();
        let (shape, context) = (config.shape(), cache.context());
        if prompt.is_empty()
            || cache.tokens() != 0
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
}
