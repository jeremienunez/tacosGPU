//! One pinned GGUF, one tokenizer, one session. Weights borrow the file.
use crate::{engine, input::bounded, row, stream, EngineStats, Result};
use std::fs::File;
use std::io::Write;
use std::path::Path;
use tacosgpu_core::{
    sha256, Error, GenerationStep, Gguf, GgufLimits, Greedy, ModelWeights, Tokenizer,
};

// Bonsai-1.7B-Q1_0.gguf, see docs/MODEL.md.
const SIZE: usize = 248_302_272;
const DIGEST: [u8; 32] = [
    0x3d, 0x7c, 0x6c, 0x90, 0xdd, 0x98, 0x71, 0x7a, 0x20, 0x3a, 0xdb, 0x22, 0xd5, 0xea, 0xcd, 0x25,
    0x81, 0x85, 0x0e, 0x40, 0xaa, 0x53, 0x27, 0xe1, 0x44, 0xb9, 0x77, 0x66, 0xca, 0xe5, 0xf7, 0xe3,
];

pub struct Model<'a, 'i> {
    pub(crate) gguf: Gguf<'a, 'i>,
    pub(crate) tokenizer: Tokenizer<'a, 'i>,
    pub(crate) longest: usize,
    pub(crate) context: usize,
}

/// Keep both backing rows alive for the call, including during generation.
pub fn with_model<T>(
    path: &Path,
    context: usize,
    run: impl FnOnce(&Model<'_, '_>) -> Result<T>,
) -> Result<T> {
    let file = File::open(path).map_err(|_| "cannot open model")?;
    let size = file.metadata().map_err(|_| "cannot inspect model")?.len();
    if size != SIZE as u64 {
        return Err("unexpected model size (expected the pinned Bonsai 1.7B Q1_0 GGUF)");
    }
    let bytes = bounded(file, SIZE)?;
    if bytes.len() != SIZE || sha256(&bytes) != DIGEST {
        return Err("model does not match the pinned Bonsai SHA-256");
    }
    // The pinned directory has 32 metadata entries and 310 tensors.
    let mut places = [0; 512];
    let gguf =
        Gguf::parse(&bytes, &GgufLimits::default(), &mut places).map_err(|_| "invalid GGUF")?;
    let rows = Tokenizer::rows(&gguf).map_err(|_| "invalid vocabulary")?;
    let mut index = row(rows.index)?;
    let tokenizer = Tokenizer::read(&gguf, &mut index, &mut row(rows.building)?)
        .map_err(|_| "invalid tokenizer")?;
    let count = u32::try_from(tokenizer.token_count()).map_err(|_| "vocabulary too large")?;
    let mut longest = 0;
    for id in 0..count {
        let length = tokenizer.token_bytes(id, &mut []).map_err(|_| "invalid token")?;
        longest = longest.max(length);
    }
    run(&Model { gguf, tokenizer, longest, context })
}

/// Checked views and the four caller-owned rows for one request.
pub struct Prepared<'a, 'i> {
    weights: ModelWeights<'a, 'i>,
    eos: u32,
    threads: usize,
    cache: Vec<f32>,
    state: Vec<f32>,
    work: Vec<f32>,
    scores: Vec<f32>,
}

impl<'a, 'i> Model<'a, 'i> {
    /// Read checked weight views without allocating a generation session.
    pub fn weights(&self) -> Result<ModelWeights<'a, 'i>> {
        ModelWeights::read(&self.gguf).map_err(|_| "invalid model weights")
    }

    /// Separate allocation and weight validation from prompt evaluation.
    pub fn prepare(&self) -> Result<Prepared<'a, 'i>> {
        self.prepare_with_threads(None)
    }

    /// Select automatic native dispatch or request one to four threads,
    /// including the caller. One explicitly selects the scalar reference.
    pub fn prepare_with_threads(&self, threads: Option<usize>) -> Result<Prepared<'a, 'i>> {
        let threads = engine::threads(threads)?;
        let weights = self.weights()?;
        let config = weights.configuration();
        let cache = row(config.cache_len(self.context).map_err(|_| "invalid context")?)?;
        let state = row(config.shape().embedding)?;
        let work =
            row(config.block_working_len(self.context).map_err(|_| "invalid workspace size")?)?;
        let scores = row(config.shape().vocabulary)?;
        Ok(Prepared {
            threads,
            weights,
            eos: self.tokenizer.end_token(),
            cache,
            state,
            work,
            scores,
        })
    }

    pub fn generate(
        &self,
        prompt: &[u32],
        limit: usize,
        trace: bool,
        out: impl Write,
        log: impl Write,
    ) -> Result<()> {
        self.generate_with_threads(prompt, limit, trace, out, log, None)
    }

    pub fn generate_with_threads(
        &self,
        prompt: &[u32],
        limit: usize,
        trace: bool,
        out: impl Write,
        log: impl Write,
        threads: Option<usize>,
    ) -> Result<()> {
        self.prepare_with_threads(threads)?.run(prompt, limit, |step| {
            stream(self.longest, trace, out, log, step, |id, bytes| {
                self.tokenizer.token_bytes(id, bytes)
            })
        })
    }
}

impl Prepared<'_, '_> {
    /// Call the consumer immediately after prefill. Each step advances the
    /// same greedy session used by the text command.
    pub fn run<T>(
        self,
        prompt: &[u32],
        limit: usize,
        consume: impl FnOnce(
            &mut dyn FnMut() -> std::result::Result<GenerationStep, Error>,
        ) -> Result<T>,
    ) -> Result<T> {
        self.run_with_stats(prompt, limit, || (), consume).map(|(value, _)| value)
    }

    /// Call before_prefill after selecting an engine and starting its helpers.
    /// Return the consumer's value and actual counters after joining all helpers.
    pub fn run_with_stats<T>(
        mut self,
        prompt: &[u32],
        limit: usize,
        before_prefill: impl FnOnce(),
        consume: impl FnOnce(
            &mut dyn FnMut() -> std::result::Result<GenerationStep, Error>,
        ) -> Result<T>,
    ) -> Result<(T, EngineStats)> {
        let config = self.weights.configuration();
        let shape = config.shape();
        // K/V rows never exceed query width in grouped-query attention.
        let columns =
            shape.embedding.max(config.feed_forward()).max(config.attention().query_len());
        let rows = columns.max(shape.vocabulary).div_ceil(self.threads);
        engine::with_engine(
            self.threads,
            || engine::Rows::new(columns, rows),
            |engine| {
                before_prefill();
                let mut session = Greedy::new_with(
                    &self.weights,
                    prompt,
                    self.eos,
                    limit,
                    (&mut self.cache, &mut self.state, &mut self.work),
                    engine,
                )
                .map_err(|_| "cannot prefill prompt")?;
                consume(&mut || session.step_with(&mut self.work, &mut self.scores, engine))
            },
        )
    }
}
