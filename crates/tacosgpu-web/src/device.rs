//! One suspension per batch. Only completed IDs cross back to Rust.
#![allow(unsafe_code)]
use super::{resident::*, row, Failure, Stop, CONTEXT};
use tacosgpu_core::{Gguf, GgufLimits, Markers, ModelWeights, Q1Matrix, TextOut, Tokenizer};

#[no_mangle]
pub extern "C" fn gpu_plan(binding: u32, groups: u32, budget: u32) -> u32 {
    u32::from(fits(binding, groups, budget))
}
#[no_mangle]
pub extern "C" fn gpu_bytes() -> u32 {
    GPU_BYTES
}
#[no_mangle]
pub extern "C" fn gpu_arena() -> u32 {
    ARENA_BYTES
}
#[no_mangle]
pub extern "C" fn gpu_batch() -> usize {
    BATCH
}

#[link(wasm_import_module = "env")]
extern "C" {
    fn next(ids: *const u32, prompt: usize, limit: usize, done: usize, result: *mut u32) -> usize;
    fn request(
        input: *mut u8,
        status: u32,
        weights: *const u32,
        gains: *const f32,
        turns: *const f32,
    ) -> usize;
}

fn offset(m: Q1Matrix<'_>) -> u32 {
    m.packed_bytes().as_ptr() as u32
}

pub(super) fn serve(
    file: &super::Bonsai,
    input: &mut [u8],
    mut emit: impl FnMut(Option<u32>, &str),
) -> Result<(), Failure> {
    let bad = Failure::InvalidModel;
    let mut places = [0; 512];
    let gguf = Gguf::parse(&file.0, &GgufLimits::default(), &mut places).map_err(|_| bad)?;
    let rows = Tokenizer::rows(&gguf).map_err(|_| bad)?;
    let mut index = row(rows.index)?;
    let tokenizer =
        Tokenizer::read(&gguf, &mut index, &mut row(rows.building)?).map_err(|_| bad)?;
    let model = ModelWeights::read(&gguf).map_err(|_| bad)?;
    let mut pointers = [0u32; LAYERS * 7 + 1];
    let mut gains: Vec<f32> = row(GAINS)?;
    let mut turns: Vec<f32> = row(TURNS)?;
    let mut left = &mut gains[..];
    for layer in 0..LAYERS {
        let w = model.block(layer).ok_or(bad)?;
        let matrices =
            [w.queries(), w.keys(), w.values(), w.attention_output(), w.gate(), w.up(), w.down()];
        pointers[layer * 7..layer * 7 + 7].copy_from_slice(&matrices.map(offset));
        for g in [w.attention_gains(), w.query_gains(), w.key_gains(), w.feed_forward_gains()] {
            let (dst, rest) = left.split_at_mut(g.len());
            g.write(dst).map_err(|_| bad)?;
            left = rest;
        }
    }
    pointers[LAYERS * 7] = offset(model.tokens());
    model.output_gains().write(left).map_err(|_| bad)?;
    let config = model.configuration();
    for pos in 0..CONTEXT {
        config
            .positions()
            .write_table(pos as u32, &mut turns[pos * 128..][..128])
            .map_err(|_| bad)?;
    }
    let mut status = 0;
    loop {
        // SAFETY: JSPI holds this single worker stack between requests.
        // The host may only write the fixed input row while it is borrowed.
        // Metadata and weights are read-only and have the same lifetime.
        let word = unsafe {
            request(input.as_mut_ptr(), status, pointers.as_ptr(), gains.as_ptr(), turns.as_ptr())
        };
        if word == 0 {
            return Ok(());
        }
        let n = word & 0x1ffff;
        let limit = word >> 17;
        let Some(bytes) = input.get(..n) else { return Err(Failure::InvalidPrompt) };
        status = match decode(&tokenizer, bytes, limit, &mut emit) {
            Ok(stop) => stop as u32,
            Err(error) => error as u32,
        };
    }
}

fn decode(
    tokenizer: &Tokenizer<'_, '_>,
    bytes: &[u8],
    limit: usize,
    emit: &mut impl FnMut(Option<u32>, &str),
) -> Result<Stop, Failure> {
    let bad = Failure::InvalidModel;
    let invalid = Failure::InvalidPrompt;
    super::check_input(bytes.len(), limit)?;
    let text = std::str::from_utf8(bytes).map_err(|_| invalid)?;
    let mut tokens = [0; CONTEXT];
    let mut work = row(Tokenizer::working_len(bytes.len()).ok_or(invalid)?)?;
    let n = tokenizer.encode(text, Markers::AsText, &mut work, &mut tokens).map_err(|_| invalid)?;
    super::check_request(bytes.len(), n, limit)?;
    let ids = &tokens[..n];
    let mut piece = [0; 512];
    let mut whole = [0; (512 + 3) * 3];
    let mut text = TextOut::new();
    let mut done = 0;
    let mut batch = [0u32; BATCH];
    super::worker::start(ids.len());
    while done < limit {
        // SAFETY: JSPI holds this stack until the import returns. The paired
        // host takes only bounded views and writes at most BATCH IDs. It
        // never re-enters WASM. A rejected operation discards the worker.
        let n = unsafe { next(ids.as_ptr(), ids.len(), limit, done, batch.as_mut_ptr()) };
        if n == 0 || n > BATCH.min(limit - done) {
            return Err(Failure::GenerationFailed);
        }
        for &id in &batch[..n] {
            if id == tokenizer.end_token() {
                emit(None, text.end());
                return Ok(Stop::Eos);
            }
            let len = tokenizer.token_bytes(id, &mut piece).map_err(|_| bad)?;
            let chunk =
                text.push(&piece[..len], &mut whole).map_err(|_| Failure::GenerationFailed)?;
            emit(Some(id), chunk);
            done += 1;
        }
    }
    emit(None, text.end());
    Ok(Stop::Limit)
}
