//! The keys of the model family that a hybrid file must hold, each with its
//! type, and the refusal of a key that is not read.
use super::rotation;
use crate::{Gguf, GgufType, GgufValue, ModelRefusal};

const ARCHITECTURE: &str = "qwen35";
const TOKENS: &str = "tokenizer.ggml.tokens";
/// A key of this family that is not in the list changes what the reference
/// runtime computes, or may: the engine cannot tell.
const FAMILY: &str = "qwen35.";
const BLOCKS: &str = "qwen35.block_count";
const CONTEXT: &str = "qwen35.context_length";
pub(super) const EMBEDDING: &str = "qwen35.embedding_length";
pub(super) const FEED_FORWARD: &str = "qwen35.feed_forward_length";
pub(super) const HEADS: &str = "qwen35.attention.head_count";
pub(super) const KV_HEADS: &str = "qwen35.attention.head_count_kv";
pub(super) const KEY_LENGTH: &str = "qwen35.attention.key_length";
pub(super) const VALUE_LENGTH: &str = "qwen35.attention.value_length";
const EPSILON: &str = "qwen35.attention.layer_norm_rms_epsilon";
pub(super) const SECTIONS: &str = "qwen35.rope.dimension_sections";
pub(super) const FREQ_BASE: &str = "qwen35.rope.freq_base";
pub(super) const ROTARY: &str = "qwen35.rope.dimension_count";
const KERNEL: &str = "qwen35.ssm.conv_kernel";
const STATE: &str = "qwen35.ssm.state_size";
pub(super) const KEY_HEADS: &str = "qwen35.ssm.group_count";
pub(super) const VALUE_HEADS: &str = "qwen35.ssm.time_step_rank";
pub(super) const INNER: &str = "qwen35.ssm.inner_size";
const INTERVAL: &str = "qwen35.full_attention_interval";
const READ: [&str; 18] = [
    BLOCKS,
    CONTEXT,
    EMBEDDING,
    FEED_FORWARD,
    HEADS,
    KV_HEADS,
    KEY_LENGTH,
    VALUE_LENGTH,
    EPSILON,
    SECTIONS,
    FREQ_BASE,
    ROTARY,
    KERNEL,
    STATE,
    KEY_HEADS,
    VALUE_HEADS,
    INNER,
    INTERVAL,
];
/// A token has four positions: one section of pairs for each.
const POSITIONS: usize = 4;
const WORD: usize = 4;

/// What the keys of the family declare, before anything is made of them.
pub(super) struct Declared {
    pub(super) blocks: usize,
    pub(super) trained_context: usize,
    pub(super) embedding: usize,
    pub(super) feed_forward: usize,
    pub(super) vocabulary: usize,
    pub(super) heads: usize,
    pub(super) kv_heads: usize,
    pub(super) key_length: usize,
    pub(super) value_length: usize,
    pub(super) rms_epsilon: f32,
    pub(super) sections: [usize; POSITIONS],
    pub(super) freq_base: f32,
    pub(super) rotary: usize,
    pub(super) kernel: usize,
    pub(super) state: usize,
    pub(super) key_heads: usize,
    pub(super) value_heads: usize,
    pub(super) inner: usize,
    pub(super) interval: usize,
}

/// Every key must be present, with the one accepted type: the defaults that
/// llama.cpp applies to absent keys are not reproduced.
pub(super) fn read(gguf: &Gguf<'_, '_>) -> Result<Declared, ModelRefusal> {
    match gguf.metadata("general.architecture") {
        Some(GgufValue::String(ARCHITECTURE)) => {}
        _ => return Err(ModelRefusal::UnsupportedArchitecture),
    }
    let rms_epsilon = float(gguf, EPSILON)?;
    // What the normalization accepts: a number of zero or more.
    if !(rms_epsilon.is_finite() && rms_epsilon >= 0.0) {
        return Err(ModelRefusal::InvalidKey(EPSILON));
    }
    Ok(Declared {
        blocks: count(gguf, BLOCKS)?,
        trained_context: count(gguf, CONTEXT)?,
        embedding: count(gguf, EMBEDDING)?,
        feed_forward: count(gguf, FEED_FORWARD)?,
        vocabulary: vocabulary(gguf)?,
        heads: count(gguf, HEADS)?,
        kv_heads: count(gguf, KV_HEADS)?,
        key_length: count(gguf, KEY_LENGTH)?,
        value_length: count(gguf, VALUE_LENGTH)?,
        rms_epsilon,
        sections: sections(gguf)?,
        freq_base: float(gguf, FREQ_BASE)?,
        rotary: count(gguf, ROTARY)?,
        kernel: count(gguf, KERNEL)?,
        state: count(gguf, STATE)?,
        key_heads: count(gguf, KEY_HEADS)?,
        value_heads: count(gguf, VALUE_HEADS)?,
        inner: count(gguf, INNER)?,
        interval: count(gguf, INTERVAL)?,
    })
}

/// The first pair of the file, if any, whose key is not read and may change
/// the computation. The keys are read in the index of the reader: walking the
/// pairs would read again every text of the lists of the tokenizer.
pub(super) fn refuse_unread(gguf: &Gguf<'_, '_>) -> Result<(), ModelRefusal> {
    let unread = |key: &str| {
        let of_the_model = key.starts_with(FAMILY) && !READ.contains(&key);
        of_the_model || (key.starts_with(rotation::FAMILY) && !rotation::READ.contains(&key))
    };
    match gguf.first_pair_where(unread) {
        Some(pair) => Err(ModelRefusal::UnknownKey { pair }),
        None => Ok(()),
    }
}

fn count(gguf: &Gguf<'_, '_>, key: &'static str) -> Result<usize, ModelRefusal> {
    match gguf.metadata(key) {
        None => Err(ModelRefusal::MissingKey(key)),
        Some(GgufValue::U32(value)) if value != 0 => {
            usize::try_from(value).map_err(|_| ModelRefusal::SizeOverflow)
        }
        Some(_) => Err(ModelRefusal::InvalidKey(key)),
    }
}

fn float(gguf: &Gguf<'_, '_>, key: &'static str) -> Result<f32, ModelRefusal> {
    match gguf.metadata(key) {
        None => Err(ModelRefusal::MissingKey(key)),
        Some(GgufValue::F32(value)) => Ok(value),
        Some(_) => Err(ModelRefusal::InvalidKey(key)),
    }
}

fn vocabulary(gguf: &Gguf<'_, '_>) -> Result<usize, ModelRefusal> {
    match gguf.metadata(TOKENS) {
        None => Err(ModelRefusal::MissingKey(TOKENS)),
        Some(GgufValue::Array(tokens))
            if tokens.element_type() == GgufType::String && !tokens.is_empty() =>
        {
            Ok(tokens.len())
        }
        Some(_) => Err(ModelRefusal::InvalidKey(TOKENS)),
    }
}

/// Four whole numbers of 32 bits, none under zero.
fn sections(gguf: &Gguf<'_, '_>) -> Result<[usize; POSITIONS], ModelRefusal> {
    let invalid = ModelRefusal::InvalidKey(SECTIONS);
    let list = match gguf.metadata(SECTIONS) {
        None => return Err(ModelRefusal::MissingKey(SECTIONS)),
        Some(GgufValue::Array(list))
            if list.element_type() == GgufType::I32 && list.len() == POSITIONS =>
        {
            list
        }
        Some(_) => return Err(invalid),
    };
    let mut found = [0_usize; POSITIONS];
    for (section, stored) in found.iter_mut().zip(list.payload().chunks_exact(WORD)) {
        let number = <[u8; WORD]>::try_from(stored).map(i32::from_le_bytes).map_err(|_| invalid)?;
        *section = usize::try_from(number).map_err(|_| invalid)?;
    }
    Ok(found)
}
