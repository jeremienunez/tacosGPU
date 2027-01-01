//! One pinned GGUF, one tokenizer, one session. Weights borrow the file.
//! The 1.7B file keeps its loader; an admitted hybrid file is opened by hybrid.
use crate::{
    engine, hybrid, index_len, input::bounded, row, stream, Admitted, Prepared, Result, ADMITTED,
};
use std::fs::File;
use std::io::Write;
use std::path::Path;
use tacosgpu_core::{
    sha256, Gguf, GgufLimits, HybridWeights, KvStorage, Limits, ModelWeights, ReplyOut, Tokenizer,
};

// Bonsai-1.7B-Q1_0.gguf, see docs/MODEL.md.
pub(crate) const SIZE: usize = 248_302_272;
const DIGEST: [u8; 32] = [
    0x3d, 0x7c, 0x6c, 0x90, 0xdd, 0x98, 0x71, 0x7a, 0x20, 0x3a, 0xdb, 0x22, 0xd5, 0xea, 0xcd, 0x25,
    0x81, 0x85, 0x0e, 0x40, 0xaa, 0x53, 0x27, 0xe1, 0x44, 0xb9, 0x77, 0x66, 0xca, 0xe5, 0xf7, 0xe3,
];

const NOT_PINNED: &str = "model does not match the pinned Bonsai SHA-256";
/// What the settings of a request on the 1.7B file may be before its file is
/// read: the threads that its command always had, and a context that only
/// the file says. The width is asked of no setting of this file.
pub(crate) const OPEN: Limits = Limits {
    context: u64::MAX,
    threads: engine::MAX_THREADS as u64,
    width: u64::MAX,
    machine: usize::MAX as u64,
    hybrid: false,
};

pub struct Model<'a, 'i> {
    pub(crate) gguf: Gguf<'a, 'i>,
    pub(crate) tokenizer: Tokenizer<'a, 'i>,
    pub(crate) longest: usize,
    pub(crate) context: usize,
}

pub(crate) fn open(path: &Path) -> Result<File> {
    let file = File::open(path).map_err(|_| "cannot open model")?;
    let size = file.metadata().map_err(|_| "cannot inspect model")?.len();
    if size != SIZE as u64 {
        return Err("unexpected model size (expected one of the admitted files, see --help)");
    }
    Ok(file)
}

/// The admitted hybrid file that has the length of the file at `path`.
pub(crate) fn hybrid_entry<'l>(path: &Path, admitted: &'l [Admitted]) -> Option<&'l Admitted> {
    Admitted::of_size(admitted, std::fs::metadata(path).ok()?.len())
}

/// Keep both backing rows alive for the call, including during generation.
/// The file is the pinned 1.7B one or a pinned hybrid one.
pub fn with_model<T>(
    path: &Path,
    context: usize,
    run: impl FnOnce(&Model<'_, '_>) -> Result<T>,
) -> Result<T> {
    with_admitted(path, context, &ADMITTED, run)
}

/// The same, with the hybrid files that the caller admits.
pub fn with_admitted<T>(
    path: &Path,
    context: usize,
    admitted: &[Admitted],
    run: impl FnOnce(&Model<'_, '_>) -> Result<T>,
) -> Result<T> {
    match hybrid_entry(path, admitted) {
        Some(entry) => hybrid::open::with_file(path, entry, context, run),
        None => with_dense(path, context, run),
    }
}

/// Every byte of the pinned 1.7B file, held to its SHA-256.
pub(crate) fn proven(path: &Path) -> Result<Vec<u8>> {
    let bytes = bounded(open(path)?, SIZE, row)?;
    match bytes.len() == SIZE && sha256(&bytes) == DIGEST {
        true => Ok(bytes),
        false => Err(NOT_PINNED),
    }
}

/// The pinned 1.7B file, by the loader that it always had.
pub(crate) fn with_dense<T>(
    path: &Path,
    context: usize,
    run: impl FnOnce(&Model<'_, '_>) -> Result<T>,
) -> Result<T> {
    let bytes = proven(path)?;
    let mut index = row(index_len(&bytes)?)?;
    let gguf =
        Gguf::parse(&bytes, &GgufLimits::default(), &mut index).map_err(|_| "invalid GGUF")?;
    with_tokenizer(gguf, context, run)
}

pub(crate) fn with_tokenizer<T>(
    gguf: Gguf<'_, '_>,
    context: usize,
    run: impl FnOnce(&Model<'_, '_>) -> Result<T>,
) -> Result<T> {
    let rows = Tokenizer::rows(&gguf).map_err(|_| "invalid vocabulary")?;
    let mut index = row(rows.index)?;
    let tokenizer = Tokenizer::read(&gguf, &mut index, &mut row(rows.building)?)
        .map_err(|_| "invalid tokenizer")?;
    let longest = tokenizer.longest_token();
    run(&Model { gguf, tokenizer, longest, context })
}

impl<'a, 'i> Model<'a, 'i> {
    /// The same model, for texts of `context` tokens. It was read without one.
    pub(crate) fn at(&self, context: usize) -> Self {
        Self { gguf: self.gguf, tokenizer: self.tokenizer.clone(), longest: self.longest, context }
    }

    /// Read checked weight views without allocating a generation session.
    pub fn weights(&self) -> Result<ModelWeights<'a, 'i>> {
        ModelWeights::read(&self.gguf).map_err(|_| "invalid model weights")
    }

    /// Read the checked weights of a hybrid file: every tensor is walked once.
    pub fn hybrid_weights(&self) -> Result<HybridWeights<'a, 'i>> {
        HybridWeights::read(&self.gguf).map_err(|_| "invalid model weights")
    }

    /// Separate allocation and weight validation from prompt evaluation.
    pub fn prepare(&self) -> Result<Prepared<'a, 'i>> {
        self.prepare_with_threads(None)
    }

    /// Select automatic native dispatch or request one to four threads,
    /// including the caller. One explicitly selects the scalar reference.
    pub fn prepare_with_threads(&self, threads: Option<usize>) -> Result<Prepared<'a, 'i>> {
        self.prepare_in(KvStorage::F32, threads)
    }

    /// The same, with the keys and values of the text in a format of the caller's.
    pub fn prepare_in(
        &self,
        storage: KvStorage,
        threads: Option<usize>,
    ) -> Result<Prepared<'a, 'i>> {
        let threads = engine::threads(threads)?;
        let (weights, end) = (self.weights()?, self.tokenizer.end_token());
        Prepared::new(weights, (self.context, storage), end, threads)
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
        self.write(self.prepare_with_threads(threads)?, prompt, limit, trace, out, log)
    }

    /// Write the tokens of a prepared request as they come.
    pub(crate) fn write(
        &self,
        prepared: Prepared<'a, 'i>,
        prompt: &[u32],
        limit: usize,
        trace: bool,
        out: impl Write,
        log: impl Write,
    ) -> Result<()> {
        prepared.run(prompt, limit, |step| {
            stream(self.longest, trace, ReplyOut::plain(), out, log, step, |id, bytes| {
                self.tokenizer.token_bytes(id, bytes)
            })
        })
    }
}
