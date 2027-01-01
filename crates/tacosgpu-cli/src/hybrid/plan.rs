//! The memory plan of a hybrid file, counted from its directory before any
//! weight is read. The items are those of the 1.7B plan, with the figures of
//! the hybrid configuration.
use super::run::helper_shape;
use crate::{at_context, Model, NativePlan, Result, NO_ROOM};
use tacosgpu_core::{HybridBytes, HybridConfiguration, Tokenizer, WorkingBytes};

/// A file whose parts count more than the whole.
const OVERFLOW: &str = "memory plan overflow";
/// The bytes of one 32-bit value, and of one place of the index of the reader.
const WORD: usize = core::mem::size_of::<f32>();
const PLACE: usize = core::mem::size_of::<usize>();
/// What a stream of text keeps beside one token: three bytes kept back, each
/// worth three once replaced.
const STREAM_SPARE: usize = 9;

fn sum(values: &[usize]) -> Result<usize> {
    values.iter().copied().try_fold(0usize, usize::checked_add).ok_or(NO_ROOM)
}

fn times(count: usize, each: usize) -> Result<usize> {
    count.checked_mul(each).ok_or(NO_ROOM)
}

/// The plan of a request of `context` tokens and `threads` threads on the
/// file of `model`, which has `size` bytes and whose index takes `places`
/// places.
pub(crate) fn count(
    model: &Model<'_, '_>,
    (context, threads): (usize, usize),
    (size, places): (usize, usize),
) -> Result<NativePlan> {
    let gguf = &model.gguf;
    let configuration = HybridConfiguration::read(gguf).map_err(|_| "invalid configuration")?;
    let refused = |refusal| at_context(refusal, "invalid session layout");
    let fixed = HybridBytes::count(gguf, context).map_err(refused)?;
    let state = times(configuration.shape().embedding(), WORD)?;
    let working = times(configuration.working_len(context).map_err(refused)?, WORD)?;
    let session = sum(&[fixed.attention_cache, fixed.convolution, fixed.recurrent])?;
    let arena_bytes = sum(&[session, state, working, fixed.logits])?;
    let (columns, rows) = helper_shape(&configuration, threads);
    let helper_bytes = times(times(sum(&[columns, rows])?, WORD)?, threads - 1)?;

    // The text of the prompt, the row that cuts it, its tokens, and the text
    // that goes out, each at its longest.
    let tokenizer = Tokenizer::rows(gguf).map_err(|_| "invalid vocabulary")?;
    let limit = times(context, model.longest)?;
    let cutting = times(Tokenizer::working_len(limit).ok_or(NO_ROOM)?, WORD)?;
    let stream = sum(&[times(model.longest, WORD)?, STREAM_SPARE])?;
    let text_bytes = sum(&[limit, 1, cutting, times(context, WORD)?, stream])?;

    // Weights, scales and stored vocabulary are views into one file.
    let recorded = sum(&[fixed.weights, fixed.scales, fixed.tokenizer])?;
    let extra = sum(&[size, 1])?.checked_sub(recorded).ok_or(OVERFLOW)?;
    let index = times(tokenizer.index, WORD)?;
    let ledger = fixed
        .plan(WorkingBytes {
            scratch: sum(&[state, helper_bytes, text_bytes, index, times(places, PLACE)?])?,
            staging: sum(&[extra, times(tokenizer.building, WORD)?])?,
            margin: 0,
        })
        .map_err(|_| NO_ROOM)?;
    let required_bytes = ledger.total_bytes().map_err(|_| NO_ROOM)?;
    Ok(NativePlan { threads, ledger, arena_bytes, helper_bytes, text_bytes, required_bytes })
}
