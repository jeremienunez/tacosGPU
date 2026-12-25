//! The keys that are read beside the figures of the memory plan, each with
//! its type, and the refusal of a key that is not read.
use crate::{Gguf, GgufValue, ModelRefusal, RotaryScaling};

pub(super) const KV_HEADS: &str = "qwen3.attention.head_count_kv";
pub(super) const KEY_LENGTH: &str = "qwen3.attention.key_length";
pub(super) const VALUE_LENGTH: &str = "qwen3.attention.value_length";
const FEED_FORWARD: &str = "qwen3.feed_forward_length";
pub(super) const HEADS: &str = "qwen3.attention.head_count";
const EPSILON: &str = "qwen3.attention.layer_norm_rms_epsilon";
pub(super) const FREQ_BASE: &str = "qwen3.rope.freq_base";
const SCALING: &str = "qwen3.rope.scaling.type";
pub(super) const FACTOR: &str = "qwen3.rope.scaling.factor";
const ORIGINAL_CONTEXT: &str = "qwen3.rope.scaling.original_context_length";
/// The only way of extending the positions that is read.
const YARN: &str = "yarn";

/// A key of this family that is not in the list changes what the reference
/// runtime computes, or may: the engine cannot tell.
const FAMILY: &str = "qwen3.";
const READ: [&str; 13] = [
    "qwen3.block_count",
    "qwen3.context_length",
    "qwen3.embedding_length",
    KV_HEADS,
    KEY_LENGTH,
    VALUE_LENGTH,
    FEED_FORWARD,
    HEADS,
    EPSILON,
    FREQ_BASE,
    SCALING,
    FACTOR,
    ORIGINAL_CONTEXT,
];
/// The keys of this family fold rotations into the weights: none is read.
const FOLDED_FAMILY: &str = "prism.";

/// What the keys say beside the figures of the memory plan.
pub(super) struct Declared {
    pub(super) feed_forward: usize,
    pub(super) heads: usize,
    pub(super) rms_epsilon: f32,
    pub(super) freq_base: f32,
    pub(super) scaling: RotaryScaling,
}

/// Every key must be present, with the one accepted type: the defaults that
/// llama.cpp applies to absent keys are not reproduced.
pub(super) fn read(gguf: &Gguf<'_, '_>) -> Result<Declared, ModelRefusal> {
    let feed_forward = count(gguf, FEED_FORWARD)?;
    let heads = count(gguf, HEADS)?;
    let rms_epsilon = float(gguf, EPSILON)?;
    // What the normalization accepts: a number of zero or more.
    if !(rms_epsilon.is_finite() && rms_epsilon >= 0.0) {
        return Err(ModelRefusal::InvalidKey(EPSILON));
    }
    let freq_base = float(gguf, FREQ_BASE)?;
    match gguf.metadata(SCALING) {
        None => return Err(ModelRefusal::MissingKey(SCALING)),
        Some(GgufValue::String(YARN)) => {}
        Some(GgufValue::String(_)) => return Err(ModelRefusal::UnsupportedScaling),
        Some(_) => return Err(ModelRefusal::InvalidKey(SCALING)),
    }
    let factor = float(gguf, FACTOR)?;
    let original_context = positive(gguf, ORIGINAL_CONTEXT)?;
    let scaling = RotaryScaling::Yarn { factor, original_context };
    Ok(Declared { feed_forward, heads, rms_epsilon, freq_base, scaling })
}

/// The first pair of the file, if any, whose key is not read and may change
/// the computation. The keys are read in the index of the reader: walking the
/// pairs would read again every text of the lists of the tokenizer.
pub(super) fn refuse_unread(gguf: &Gguf<'_, '_>) -> Result<(), ModelRefusal> {
    let unread = |key: &str| {
        let of_the_model = key.starts_with(FAMILY) && !READ.contains(&key);
        of_the_model || key.starts_with(FOLDED_FAMILY)
    };
    match gguf.first_pair_where(unread) {
        Some(pair) => Err(ModelRefusal::UnknownKey { pair }),
        None => Ok(()),
    }
}

fn positive(gguf: &Gguf<'_, '_>, key: &'static str) -> Result<u32, ModelRefusal> {
    match gguf.metadata(key) {
        None => Err(ModelRefusal::MissingKey(key)),
        Some(GgufValue::U32(value)) if value != 0 => Ok(value),
        Some(_) => Err(ModelRefusal::InvalidKey(key)),
    }
}

fn count(gguf: &Gguf<'_, '_>, key: &'static str) -> Result<usize, ModelRefusal> {
    usize::try_from(positive(gguf, key)?).map_err(|_| ModelRefusal::SizeOverflow)
}

fn float(gguf: &Gguf<'_, '_>, key: &'static str) -> Result<f32, ModelRefusal> {
    match gguf.metadata(key) {
        None => Err(ModelRefusal::MissingKey(key)),
        Some(GgufValue::F32(value)) => Ok(value),
        Some(_) => Err(ModelRefusal::InvalidKey(key)),
    }
}
