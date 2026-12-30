//! The bytes that the file fixes, item by item, and the plan they start.
use super::kv_storage::KvStorage;
use super::ledger::MemoryPlan;
use super::model_shape::ModelShape;
use super::refusal::ModelRefusal;
use super::tokenizer_bytes::tokenizer_bytes;
use crate::{Gguf, GgufTensorType, PTQ1_BYTES, Q1_BYTES, Q1_WEIGHTS};

/// Of the bytes of one Q1_0 block, those that hold one sign per weight.
const Q1_SIGN_BYTES: usize = Q1_WEIGHTS / 8;
/// The others hold the scale of the block.
const Q1_SCALE_BYTES: usize = Q1_BYTES - Q1_SIGN_BYTES;

/// The payload bytes of every tensor, less the scales, and the scales of the
/// Q1_0 and PTQ1_0 blocks. Weights first, scales second. A sum that does not
/// fit is refused (`SizeOverflow`).
pub(super) fn payload_bytes(gguf: &Gguf<'_, '_>) -> Result<(usize, usize), ModelRefusal> {
    let (mut weights, mut scales) = (0_usize, 0_usize);
    for tensor in gguf.tensors() {
        // The reader accepted a Q1_0 payload only as whole blocks.
        let own_scales = match tensor.kind() {
            GgufTensorType::Q1 => tensor.byte_len() / Q1_BYTES * Q1_SCALE_BYTES,
            // A PTQ1_0 block ends with a scale of the same size.
            GgufTensorType::Ptq1 => tensor.byte_len() / PTQ1_BYTES * Q1_SCALE_BYTES,
            GgufTensorType::F32 | GgufTensorType::F16 => 0,
        };
        let own_weights = tensor.byte_len().saturating_sub(own_scales);
        weights = weights.checked_add(own_weights).ok_or(ModelRefusal::SizeOverflow)?;
        scales = scales.checked_add(own_scales).ok_or(ModelRefusal::SizeOverflow)?;
    }
    Ok((weights, scales))
}

/// The bytes that a model file fixes, for one context. Arithmetic on the
/// directory: nothing is loaded and nothing is measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelBytes {
    /// Every tensor payload, less the scales.
    pub weights: usize,
    /// The scales of the Q1_0 blocks.
    pub scales: usize,
    /// The values stored under the keys `tokenizer.*`.
    pub tokenizer: usize,
    /// One row of logits.
    pub logits: usize,
    /// The KV cache at the requested context.
    pub kv_cache: usize,
}

/// What the engine needs beyond the file. It has no default value: the three
/// figures must be stated, even as zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkingBytes {
    /// Buffers the engine computes in.
    pub scratch: usize,
    /// Copies that exist while the model is being loaded.
    pub staging: usize,
    /// Room left for the allocator and the system.
    pub margin: usize,
}

impl ModelBytes {
    /// Count the items from the directory of a dense Qwen3 model.
    ///
    /// The directory alone is enough: `gguf` may come from
    /// `Gguf::parse_directory`, without the tensor payloads.
    pub fn count(
        gguf: &Gguf<'_, '_>,
        context: usize,
        storage: KvStorage,
    ) -> Result<Self, ModelRefusal> {
        let shape = ModelShape::read(gguf)?;
        let kv_cache = shape.kv_cache_bytes(context, storage)?;
        let logits = shape.logits_bytes()?;
        let (weights, scales) = payload_bytes(gguf)?;
        Ok(Self { weights, scales, tokenizer: tokenizer_bytes(gguf)?, logits, kv_cache })
    }

    /// The ledger, once the caller has stated what the engine adds. The
    /// recurrent state is zero: a dense Qwen3 model has none.
    pub const fn plan(&self, working: WorkingBytes) -> MemoryPlan {
        MemoryPlan {
            weights: self.weights,
            scales: self.scales,
            tokenizer: self.tokenizer,
            scratch: working.scratch,
            logits: self.logits,
            kv_cache: self.kv_cache,
            recurrent_state: 0,
            staging: working.staging,
            margin: working.margin,
        }
    }
}
