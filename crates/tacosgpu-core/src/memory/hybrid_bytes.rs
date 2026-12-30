//! The bytes that a hybrid file and a session fix, item by item.
use super::ledger::MemoryPlan;
use super::model_bytes::{payload_bytes, WorkingBytes};
use super::refusal::ModelRefusal;
use super::tokenizer_bytes::tokenizer_bytes;
use crate::{Gguf, HybridConfiguration};

/// The bytes of one 32-bit value.
const F32_BYTES: usize = core::mem::size_of::<f32>();

/// A count of 32-bit values, in bytes. A count that does not fit is refused
/// (`SizeOverflow`).
fn f32_bytes(values: usize) -> Result<usize, ModelRefusal> {
    values.checked_mul(F32_BYTES).ok_or(ModelRefusal::SizeOverflow)
}

/// The bytes that a hybrid file and a session of one context fix, item by item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HybridBytes {
    /// Every tensor payload, less the scales.
    pub weights: usize,
    /// The scales of the PTQ1_0 blocks.
    pub scales: usize,
    /// The values stored under the keys `tokenizer.*`.
    pub tokenizer: usize,
    /// One row of scores: vocabulary times four bytes.
    pub logits: usize,
    /// The attention cache: `cache_len(context)` times four bytes.
    pub attention_cache: usize,
    /// The convolution memory: `convolution_len()` times four bytes.
    pub convolution: usize,
    /// The recurrent memory: `recurrent_len()` times four bytes.
    pub recurrent: usize,
    /// The working row plus the sums: `(working_len(context) + sums_len())`
    /// times four bytes.
    pub working: usize,
}

impl HybridBytes {
    /// Count the items from the directory of a hybrid model for `context`.
    ///
    /// The directory alone is enough: `gguf` may come from
    /// `Gguf::parse_directory`, without the tensor payloads. Every field is
    /// in bytes. A context outside the trained range is refused
    /// (`ContextOutOfRange`), and a count that does not fit is refused
    /// (`SizeOverflow`).
    pub fn count(gguf: &Gguf<'_, '_>, context: usize) -> Result<Self, ModelRefusal> {
        let configuration = HybridConfiguration::read(gguf)?;
        let attention_cache = f32_bytes(configuration.cache_len(context)?)?;
        let convolution = f32_bytes(configuration.convolution_len()?)?;
        let recurrent = f32_bytes(configuration.recurrent_len()?)?;
        let working_values = configuration
            .working_len(context)?
            .checked_add(configuration.sums_len()?)
            .ok_or(ModelRefusal::SizeOverflow)?;
        let working = f32_bytes(working_values)?;
        let logits = f32_bytes(configuration.shape().vocabulary())?;
        let (weights, scales) = payload_bytes(gguf)?;
        let tokenizer = tokenizer_bytes(gguf)?;
        Ok(Self {
            weights,
            scales,
            tokenizer,
            logits,
            attention_cache,
            convolution,
            recurrent,
            working,
        })
    }

    /// The ledger: `kv_cache` is `attention_cache`, `recurrent_state` is
    /// `convolution + recurrent`, and `scratch` adds the caller's `scratch`
    /// to `working`. `staging` and `margin` are those of the caller. Sums
    /// are checked (`SizeOverflow`).
    pub fn plan(&self, working: WorkingBytes) -> Result<MemoryPlan, ModelRefusal> {
        let scratch =
            self.working.checked_add(working.scratch).ok_or(ModelRefusal::SizeOverflow)?;
        let recurrent_state =
            self.convolution.checked_add(self.recurrent).ok_or(ModelRefusal::SizeOverflow)?;
        Ok(MemoryPlan {
            weights: self.weights,
            scales: self.scales,
            tokenizer: self.tokenizer,
            scratch,
            logits: self.logits,
            kv_cache: self.attention_cache,
            recurrent_state,
            staging: working.staging,
            margin: working.margin,
        })
    }
}
