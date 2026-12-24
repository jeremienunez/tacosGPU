//! The bytes of the stored tokenizer.
use super::refusal::ModelRefusal;
use crate::{Gguf, GgufValue};

const PREFIX: &str = "tokenizer.";

/// Bytes of the values stored under the keys `tokenizer.*`.
///
/// A number counts its own size, a text its bytes, a list its stored
/// elements: for a list of texts, each text with its eight-byte length.
/// A tokenizer at work needs at least this, plus what it builds to search.
pub(super) fn tokenizer_bytes(gguf: &Gguf<'_, '_>) -> Result<usize, ModelRefusal> {
    gguf.metadata_iter()
        .filter(|(key, _)| key.starts_with(PREFIX))
        .try_fold(0_usize, |bytes, (_, value)| bytes.checked_add(stored_bytes(&value)))
        .ok_or(ModelRefusal::SizeOverflow)
}

fn stored_bytes(value: &GgufValue<'_>) -> usize {
    match value {
        GgufValue::U8(_) | GgufValue::I8(_) | GgufValue::Bool(_) => 1,
        GgufValue::U16(_) | GgufValue::I16(_) => 2,
        GgufValue::U32(_) | GgufValue::I32(_) | GgufValue::F32(_) => 4,
        GgufValue::U64(_) | GgufValue::I64(_) | GgufValue::F64(_) => 8,
        GgufValue::String(text) => text.len(),
        GgufValue::Array(list) => list.payload().len(),
    }
}
