//! The figures a dense Qwen3 directory declares, and the KV cache and the
//! row of logits they lead to.
use super::kv_storage::KvStorage;
use super::refusal::ModelRefusal;
use crate::{Gguf, GgufType, GgufValue};

const ARCHITECTURE: &str = "qwen3";
const TOKENS: &str = "tokenizer.ggml.tokens";
/// One row of logits holds an IEEE binary32 per token of the vocabulary.
const LOGIT_BYTES: usize = 4;

/// What the directory of a dense Qwen3 model says about it.
///
/// `read` gives a shape that agrees with the tensors of its directory. A
/// shape written by hand has not been checked against anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelShape {
    /// Transformer blocks. Each keeps its own keys and values in the KV cache.
    pub blocks: usize,
    /// Width of the model: values per token between two blocks.
    pub embedding: usize,
    /// Attention heads whose keys and values are kept.
    pub kv_heads: usize,
    /// Values of one key, per head.
    pub key_length: usize,
    /// Values of one value, per head.
    pub value_length: usize,
    /// Tokens of the vocabulary: the length of one row of logits.
    pub vocabulary: usize,
    /// Longest context the model was trained for.
    pub trained_context: usize,
}

impl ModelShape {
    /// Read the figures, then check them against the tensors.
    ///
    /// Every key must be present, as a non-zero `u32`: the defaults that
    /// llama.cpp applies to absent keys are not reproduced.
    pub fn read(gguf: &Gguf<'_, '_>) -> Result<Self, ModelRefusal> {
        let shape = Self::declared(gguf)?;
        shape.check_tensors(gguf)?;
        Ok(shape)
    }

    /// The figures as the keys declare them, before any tensor is looked at.
    pub(crate) fn declared(gguf: &Gguf<'_, '_>) -> Result<Self, ModelRefusal> {
        match gguf.metadata("general.architecture") {
            Some(GgufValue::String(ARCHITECTURE)) => {}
            _ => return Err(ModelRefusal::UnsupportedArchitecture),
        }
        Ok(Self {
            blocks: count(gguf, "qwen3.block_count")?,
            embedding: count(gguf, "qwen3.embedding_length")?,
            kv_heads: count(gguf, "qwen3.attention.head_count_kv")?,
            key_length: count(gguf, "qwen3.attention.key_length")?,
            value_length: count(gguf, "qwen3.attention.value_length")?,
            vocabulary: vocabulary(gguf)?,
            trained_context: count(gguf, "qwen3.context_length")?,
        })
    }

    /// Bytes of a KV cache of `context` cells: for every block and every
    /// cell, one key and one value per KV head.
    ///
    /// Exactly `context` cells are counted. llama.cpp rounds a small context
    /// up to 256 cells; that is its own choice and is not reproduced.
    /// In `h4` and `h2`, a head that signs cannot mix is refused (`UnmixableHead`).
    pub fn kv_cache_bytes(
        &self,
        context: usize,
        storage: KvStorage,
    ) -> Result<usize, ModelRefusal> {
        if context == 0 || context > self.trained_context {
            let trained = self.trained_context;
            return Err(ModelRefusal::ContextOutOfRange { requested: context, trained });
        }
        storage.takes(self.key_length)?;
        storage.takes(self.value_length)?;
        let keys = storage.side_bytes(self.key_length, context);
        let values = storage.side_bytes(self.value_length, context);
        keys.zip(values)
            .and_then(|(keys, values)| keys.checked_add(values))
            .and_then(|head| head.checked_mul(self.kv_heads)?.checked_mul(self.blocks))
            .ok_or(ModelRefusal::SizeOverflow)
    }

    /// Bytes of one row of logits.
    pub fn logits_bytes(&self) -> Result<usize, ModelRefusal> {
        self.vocabulary.checked_mul(LOGIT_BYTES).ok_or(ModelRefusal::SizeOverflow)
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
