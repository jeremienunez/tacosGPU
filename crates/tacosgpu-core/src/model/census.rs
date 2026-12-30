//! Every tensor of the table found in the directory as the table says, and
//! no other.
//!
//! A bias or a separate output table would change the result; a matrix in
//! 32-bit floats would need another product. A directory is the one that the
//! engine computes with, or it gives no configuration.
use super::configuration::ModelConfiguration;
use super::tensor_table::Sort;
use crate::memory::BlockName;
use crate::{Gguf, ModelRefusal};

impl ModelConfiguration {
    pub(super) fn check_tensors(&self, gguf: &Gguf<'_, '_>) -> Result<(), ModelRefusal> {
        let (outside, inside) = (self.outside_the_blocks(), self.in_a_block());
        for sort in &outside {
            expect(gguf, sort.name, None, sort)?;
        }
        // An absent tensor ends the walk, so it takes at most one step per
        // tensor of the directory, whatever count the keys declare.
        for block in 0..self.shape.blocks {
            for sort in &inside {
                let absent = ModelRefusal::TensorMismatch { block: Some(block), tensor: sort.name };
                let name = BlockName::new(block, sort.name).ok_or(absent)?;
                expect(gguf, name.as_str(), Some(block), sort)?;
            }
        }
        for (tensor, entry) in gguf.tensors().enumerate() {
            let name = entry.name();
            let read = outside.iter().any(|sort| sort.name == name)
                || in_a_block(name, self.shape.blocks, &inside);
            if !read {
                return Err(ModelRefusal::UnknownTensor { tensor });
            }
        }
        Ok(())
    }
}

/// The tensor is there, stored as the table says, with its dimensions.
pub(crate) fn expect(
    gguf: &Gguf<'_, '_>,
    name: &str,
    block: Option<usize>,
    sort: &Sort,
) -> Result<(), ModelRefusal> {
    let mismatch = ModelRefusal::TensorMismatch { block, tensor: sort.name };
    let found = gguf.tensor(name).ok_or(mismatch)?;
    if found.kind() != sort.storage {
        return Err(ModelRefusal::TensorStorage { block, tensor: sort.name });
    }
    if found.dims() != sort.dims() {
        return Err(mismatch);
    }
    Ok(())
}

/// `blk.<block>.<tensor>` for a block under `blocks` and a tensor of the
/// table.
fn in_a_block(name: &str, blocks: usize, inside: &[Sort]) -> bool {
    block_tensor(name).is_some_and(|(block, tensor)| {
        block < blocks && inside.iter().any(|sort| sort.name == tensor)
    })
}

/// The block and the tensor of a name written `blk.<block>.<tensor>`. The
/// block is written as the reference runtime writes it: digits, without a
/// zero in front.
pub(crate) fn block_tensor(name: &str) -> Option<(usize, &str)> {
    let (index, tensor) = name.strip_prefix("blk.").and_then(|rest| rest.split_once('.'))?;
    // An index of no digit at all is no number either: `parse` refuses it.
    let digits = index.bytes().all(|byte| byte.is_ascii_digit());
    let written = digits && (index == "0" || !index.starts_with('0'));
    index.parse::<usize>().ok().filter(|_| written).map(|block| (block, tensor))
}
