//! One checked arena for the caller. Each run borrows it afresh, while
//! helpers own their transfer buffers only until the run returns.
use crate::{at_context, context_row, engine, kv::KvRows, EngineStats, Result};
use tacosgpu_core::{
    Error, GenerationStep, Greedy, KvCache, KvStorage, ModelConfiguration, ModelWeights,
    SessionLayout,
};

type Step<'s> = dyn FnMut() -> std::result::Result<GenerationStep, Error> + 's;

/// A voluntary stop is distinct from a model failure or an output limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Completion {
    Stopped(GenerationStep),
    Cancelled,
}

pub struct Prepared<'a, 'i> {
    weights: ModelWeights<'a, 'i>,
    eos: u32,
    threads: usize,
    layout: SessionLayout,
    arena: Vec<f32>,
    /// The keys and values, when they are not in the arena.
    kept: Option<KvRows>,
}

/// Upper bounds for one helper, shared by admission and execution.
pub(crate) fn helper_shape(config: &ModelConfiguration, threads: usize) -> (usize, usize) {
    let shape = config.shape();
    let columns = shape.embedding.max(config.feed_forward()).max(config.attention().query_len());
    (columns, columns.max(shape.vocabulary).div_ceil(threads))
}

impl<'a, 'i> Prepared<'a, 'i> {
    pub(crate) fn new(
        weights: ModelWeights<'a, 'i>,
        (context, storage): (usize, KvStorage),
        eos: u32,
        threads: usize,
    ) -> Result<Self> {
        let refused = |refusal| at_context(refusal, "invalid session layout");
        let config = weights.configuration();
        let counted = config.kv_layout(storage, context).map_err(refused)?;
        let kept = KvRows::beside(counted)?;
        let layout = match kept {
            None => SessionLayout::new(&config, context),
            Some(_) => SessionLayout::beside(&config, &counted),
        };
        let layout = layout.map_err(refused)?;
        Ok(Self { weights, eos, threads, layout, arena: context_row(layout.values())?, kept })
    }

    /// The KV cache, hidden state, block scratch and scores in this request.
    pub fn arena_bytes(&self) -> usize {
        self.layout.bytes() + self.kept.as_ref().map_or(0, KvRows::bytes)
    }

    /// Call the consumer immediately after prefill.
    pub fn run<T>(
        self,
        prompt: &[u32],
        limit: usize,
        consume: impl FnOnce(&mut Step<'_>) -> Result<T>,
    ) -> Result<T> {
        self.run_with_stats(prompt, limit, || (), consume).map(|(value, _)| value)
    }

    /// Time setup separately. The returned counters include helper teardown.
    pub fn run_with_stats<T>(
        mut self,
        prompt: &[u32],
        limit: usize,
        before_prefill: impl FnOnce(),
        consume: impl FnOnce(&mut Step<'_>) -> Result<T>,
    ) -> Result<(T, EngineStats)> {
        self.execute(prompt, limit, before_prefill, || false, || Err("cancelled"), consume)
    }

    /// Poll before every prompt and generated token. The sink sees only
    /// complete tokens. After a stop or error the next call starts empty.
    pub fn run_cancellable(
        &mut self,
        prompt: &[u32],
        limit: usize,
        cancelled: impl FnMut() -> bool,
        mut emit: impl FnMut(u32),
    ) -> Result<(Completion, EngineStats)> {
        self.execute(
            prompt,
            limit,
            || (),
            cancelled,
            || Ok(Completion::Cancelled),
            |step| loop {
                match step() {
                    Ok(GenerationStep::Token(id)) => emit(id),
                    Ok(end) => return Ok(Completion::Stopped(end)),
                    Err(Error::Cancelled) => return Ok(Completion::Cancelled),
                    Err(_) => return Err("generation failed"),
                }
            },
        )
    }

    fn execute<T>(
        &mut self,
        prompt: &[u32],
        limit: usize,
        before_prefill: impl FnOnce(),
        mut cancelled: impl FnMut() -> bool,
        on_cancel: impl FnOnce() -> Result<T>,
        consume: impl FnOnce(&mut Step<'_>) -> Result<T>,
    ) -> Result<(T, EngineStats)> {
        let r = self.layout.split(&mut self.arena).map_err(|_| "invalid arena")?;
        let config = self.weights.configuration();
        let (columns, rows) = helper_shape(&config, self.threads);
        let cache = match &mut self.kept {
            None => KvCache::new(&config, r.cache),
            Some(kept) => kept.room().and_then(|room| KvCache::stored(&config, room)),
        };
        let cache = cache.map_err(|_| "invalid arena")?;
        engine::with_engine(
            self.threads,
            || engine::Rows::new(columns, rows),
            |engine| {
                before_prefill();
                let mut session = match Greedy::in_cache(
                    &self.weights,
                    prompt,
                    self.eos,
                    limit,
                    (cache, r.state, r.work),
                    engine,
                    &mut cancelled,
                ) {
                    Ok(session) => session,
                    Err(Error::Cancelled) => return on_cancel(),
                    Err(_) => return Err("cannot prefill prompt"),
                };
                consume(&mut || {
                    session.step_interruptible(r.work, r.scores, engine, &mut cancelled)
                })
            },
        )
    }
}
