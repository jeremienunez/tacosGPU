//! One suspension per batch. Only completed IDs cross back to Rust.
#![allow(unsafe_code)]
use super::prompt::{encode, Input};
use super::{resident::*, row, Failure, Stop};
use tacosgpu_core::{Gguf, ModelWeights, Q1Matrix, TextOut, Tokenizer};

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

/// One request in one word, from web/gpu/generation.mjs: the bytes of the
/// input, then the quota, then a bit that tells a conversation from a text.
const QUOTA: u32 = 17;
const CHAT: u32 = 31;
const BYTES: usize = (1 << QUOTA) - 1;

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
    file.read(|gguf, tokenizer| {
        let Tables { pointers, gains, turns } = tables(gguf)?;
        // The longest token of the file, and the text that it gives.
        let longest = tokenizer.longest_token();
        let mut token = row(longest)?;
        let mut text = row(TextOut::row_len(longest).ok_or(Failure::InsufficientMemory)?)?;
        let mut status = 0;
        loop {
            // SAFETY: JSPI holds this single worker stack between requests.
            // The host may only write the fixed input row while it is borrowed.
            // Metadata and weights are read-only and have the same lifetime.
            let word = unsafe {
                let (gains, turns) = (gains.as_ptr(), turns.as_ptr());
                request(input.as_mut_ptr(), status, pointers.as_ptr(), gains, turns)
            };
            if word == 0 {
                return Ok(());
            }
            let n = word & BYTES;
            // The top bit tells a conversation from a text to continue.
            let kind = if word >> CHAT == 1 { Input::Chat } else { Input::Text };
            let limit = (word & !(1 << CHAT)) >> QUOTA;
            let Some(bytes) = input.get(..n) else { return Err(Failure::InvalidPrompt) };
            let rows = (&mut token[..], &mut text[..]);
            status = match decode((gguf, tokenizer), (bytes, kind), limit, rows, &mut emit) {
                Ok(stop) => stop as u32,
                Err(error) => error as u32,
            };
        }
    })
}

/// What the kernels read beside the weights: where each matrix starts, the
/// gains of every norm, and the turns of each position.
struct Tables {
    pointers: [u32; LAYERS * 7 + 1],
    gains: Vec<f32>,
    turns: Vec<f32>,
}

fn tables(gguf: &Gguf<'_, '_>) -> Result<Tables, Failure> {
    let bad = Failure::InvalidModel;
    let model = ModelWeights::read(gguf).map_err(|_| bad)?;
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
    for (position, row) in turns.chunks_exact_mut(TURNS / CONTEXT).enumerate() {
        config.positions().write_table(position as u32, row).map_err(|_| bad)?;
    }
    Ok(Tables { pointers, gains, turns })
}

fn decode(
    (gguf, tokenizer): (&Gguf<'_, '_>, &Tokenizer<'_, '_>),
    input: (&[u8], Input),
    limit: usize,
    (token, whole): (&mut [u8], &mut [u8]),
    emit: &mut impl FnMut(Option<u32>, &str),
) -> Result<Stop, Failure> {
    let bad = Failure::InvalidModel;
    let mut tokens = [0; CONTEXT];
    let n = encode(gguf, tokenizer, input, limit, &mut tokens)?;
    let ids = &tokens[..n];
    let (room, passes) = (CONTEXT - n, passes(n, limit));
    let mut text = TextOut::new();
    let mut done = 0;
    let mut batch = [0u32; BATCH];
    super::worker::start(ids.len());
    while done < passes {
        // SAFETY: JSPI holds this stack until the import returns. The paired
        // host takes only bounded views and writes at most BATCH IDs. It
        // never re-enters WASM. A rejected operation discards the worker.
        let n = unsafe { next(ids.as_ptr(), ids.len(), passes, done, batch.as_mut_ptr()) };
        if n == 0 || n > BATCH.min(passes - done) {
            return Err(Failure::GenerationFailed);
        }
        for &id in &batch[..n] {
            // The quota is counted first, as the processor does, then the end of the text.
            let ended = id == tokenizer.end_token();
            if ended || done == room {
                emit(None, text.end());
                return Ok(if ended { Stop::Eos } else { Stop::Context });
            }
            let len = tokenizer.token_bytes(id, token).map_err(|_| bad)?;
            let chunk = text.push(&token[..len], whole).map_err(|_| Failure::GenerationFailed)?;
            emit(Some(id), chunk);
            done += 1;
        }
    }
    emit(None, text.end());
    Ok(Stop::Limit)
}
