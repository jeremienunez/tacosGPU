//! Every tensor of the table found in the directory as the table says, block
//! by block for the kind of each block, and no other.
use super::configuration::HybridConfiguration;
use super::shape::BlockKind;
use crate::memory::BlockName;
use crate::model::{block_tensor, expect, Sort};
use crate::{Gguf, ModelRefusal};

impl HybridConfiguration<'_> {
    /// A block that holds the tensors of the other kind is refused at the
    /// first tensor of its own kind that it lacks, with its number.
    pub(super) fn check_tensors(&self, gguf: &Gguf<'_, '_>) -> Result<(), ModelRefusal> {
        let (outside, held) = self.outside_the_blocks();
        let outside = outside.get(..held).unwrap_or(&[]);
        let (attention, recurrent) = (self.attention_block(), self.recurrent_block());
        let inside = |kind: BlockKind| -> &[Sort] {
            match kind {
                BlockKind::Attention => &attention,
                BlockKind::Recurrent => &recurrent,
            }
        };
        for sort in outside {
            agreed(gguf, sort)?;
            expect(gguf, sort.name, None, sort)?;
        }
        // An absent tensor ends the walk, so it takes at most one step per
        // tensor of the directory, whatever count the keys declare.
        for block in 0..self.shape.blocks {
            for sort in self.shape.kind(block).map_or(&[][..], inside) {
                let absent = ModelRefusal::TensorMismatch { block: Some(block), tensor: sort.name };
                let name = BlockName::new(block, sort.name).ok_or(absent)?;
                expect(gguf, name.as_str(), Some(block), sort)?;
            }
        }
        for (tensor, entry) in gguf.tensors().enumerate() {
            let name = entry.name();
            let of_a_block = |(block, part): (usize, &str)| {
                self.shape
                    .kind(block)
                    .is_some_and(|kind| inside(kind).iter().any(|sort| sort.name == part))
            };
            let read = outside.iter().any(|sort| sort.name == name)
                || block_tensor(name).is_some_and(of_a_block);
            if !read {
                return Err(ModelRefusal::UnknownTensor { tensor });
            }
        }
        Ok(())
    }
}

/// A table as wide as the model whose rows are not the tokens of the
/// vocabulary is refused with both counts (`VocabularyMismatch`): the table
/// of tokens, and the output table of a model that has one of its own. Any
/// other fault of a tensor is left to the census.
fn agreed(gguf: &Gguf<'_, '_>, sort: &Sort) -> Result<(), ModelRefusal> {
    let (Some(found), &[wide, tokens]) = (gguf.tensor(sort.name), sort.dims()) else {
        return Ok(());
    };
    match *found.dims() {
        [row, rows] if row == wide && rows != tokens => {
            Err(ModelRefusal::VocabularyMismatch { tokens, rows })
        }
        _ => Ok(()),
    }
}
