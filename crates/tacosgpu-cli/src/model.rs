//! One pinned GGUF, one tokenizer, one session. Weights borrow the file.
use crate::{input::bounded, row, stream, Result};
use std::fs::File;
use std::io::Write;
use std::path::Path;
use tacosgpu_core::{sha256, Gguf, GgufLimits, Greedy, ModelWeights, Tokenizer};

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

impl Model<'_, '_> {
    pub fn generate(
        &self,
        prompt: &[u32],
        limit: usize,
        trace: bool,
        out: impl Write,
        log: impl Write,
    ) -> Result<()> {
        let weights = ModelWeights::read(&self.gguf).map_err(|_| "invalid model weights")?;
        let config = weights.configuration();
        let mut cache = row(config.cache_len(self.context).map_err(|_| "invalid context")?)?;
        let mut state = row(config.shape().embedding)?;
        let mut work =
            row(config.block_working_len(self.context).map_err(|_| "invalid workspace size")?)?;
        let mut scores = row(config.shape().vocabulary)?;
        let mut session = Greedy::new(
            &weights,
            prompt,
            self.tokenizer.end_token(),
            limit,
            &mut cache,
            &mut state,
            &mut work,
        )
        .map_err(|_| "cannot prefill prompt")?;
        stream(
            self.longest,
            trace,
            out,
            log,
            || session.step(&mut work, &mut scores),
            |id, bytes| self.tokenizer.token_bytes(id, bytes),
        )
    }
}
