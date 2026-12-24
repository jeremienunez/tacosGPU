//! The figures of a shape checked against the tensors of the directory.
//!
//! The keys of a directory are only what its writer declared. The tensors are
//! what an engine will compute with. A KV cache sized from keys that the
//! tensors contradict would be wrong, so such a directory gives no figure.
use super::block_name::BlockName;
use super::model_shape::ModelShape;
use super::refusal::ModelRefusal;
use crate::Gguf;

const EMBEDDING_TABLE: &str = "token_embd.weight";
/// In every block, the projections that produce the keys and the values.
const KEY_PROJECTION: &str = "attn_k.weight";
const VALUE_PROJECTION: &str = "attn_v.weight";

impl ModelShape {
    /// The embedding table has one row per token; each block has its two
    /// projections, as wide as the keys say; no block follows the last one.
    pub(super) fn check_tensors(&self, gguf: &Gguf<'_, '_>) -> Result<(), ModelRefusal> {
        let table = ModelRefusal::TensorMismatch { block: None, tensor: EMBEDDING_TABLE };
        self.expect(gguf, EMBEDDING_TABLE, Some(self.vocabulary), table)?;
        let projections = [
            (KEY_PROJECTION, self.kv_heads.checked_mul(self.key_length)),
            (VALUE_PROJECTION, self.kv_heads.checked_mul(self.value_length)),
        ];
        // A block that is absent ends the walk, so it takes at most one step
        // per tensor of the directory, whatever count the keys declare.
        for block in 0..self.blocks {
            for (tensor, rows) in projections {
                let refusal = ModelRefusal::TensorMismatch { block: Some(block), tensor };
                let name = BlockName::new(block, tensor).ok_or(refusal)?;
                self.expect(gguf, name.as_str(), rows, refusal)?;
            }
        }
        // An extra projection can follow a gap. Walk the directory, never
        // the range up to a potentially enormous index from a tensor name.
        for entry in gguf.tensors() {
            let Some(rest) = entry.name().strip_prefix("blk.") else {
                continue;
            };
            let Some((index, part)) = rest.split_once('.') else {
                continue;
            };
            let tensor = match part {
                KEY_PROJECTION => KEY_PROJECTION,
                VALUE_PROJECTION => VALUE_PROJECTION,
                _ => continue,
            };
            if index.is_empty() || !index.bytes().all(|byte| byte.is_ascii_digit()) {
                continue;
            }
            let block = index.parse::<usize>().map_err(|_| ModelRefusal::SizeOverflow)?;
            if block >= self.blocks {
                return Err(ModelRefusal::TensorMismatch { block: Some(block), tensor });
            }
        }
        Ok(())
    }

    /// The tensor exists, with the width of the model, then `rows`.
    fn expect(
        &self,
        gguf: &Gguf<'_, '_>,
        name: &str,
        rows: Option<usize>,
        refusal: ModelRefusal,
    ) -> Result<(), ModelRefusal> {
        match (gguf.tensor(name), rows) {
            (Some(tensor), Some(rows)) if tensor.dims() == [self.embedding, rows] => Ok(()),
            _ => Err(refusal),
        }
    }
}
