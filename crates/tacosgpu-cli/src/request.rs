//! One checked arena for the caller. Each run borrows it afresh, while
//! helpers own their transfer buffers only until the run returns.
use crate::{at_context, context_row, engine, EngineStats, Result};
use tacosgpu_core::{
    Error, GenerationStep, Greedy, ModelConfiguration, ModelWeights, SessionLayout,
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
        context: usize,
        eos: u32,
        threads: usize,
    ) -> Result<Self> {
        let layout = SessionLayout::new(&weights.configuration(), context)
            .map_err(|refusal| at_context(refusal, "invalid session layout"))?;
        Ok(Self { weights, eos, threads, layout, arena: context_row(layout.values())? })
    }

    /// The KV cache, hidden state, block scratch and scores in this request.
    pub fn arena_bytes(&self) -> usize {
        self.layout.bytes()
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
        let (columns, rows) = helper_shape(&self.weights.configuration(), self.threads);
        let r = self.layout.split(&mut self.arena).map_err(|_| "invalid arena")?;
        engine::with_engine(
            self.threads,
            || engine::Rows::new(columns, rows),
            |engine| {
                before_prefill();
                let mut session = match Greedy::new_interruptible(
                    &self.weights,
                    prompt,
                    self.eos,
                    limit,
                    (r.cache, r.state, r.work),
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
