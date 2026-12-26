//! The payload of each tensor of the table: found whole, then found finite,
//! and given as the view that an operator reads.
use super::configuration::ModelConfiguration;
use super::gains::Gains;
use super::tensor_table::Sort;
use crate::memory::BlockName;
use crate::{Error, Gguf, GgufError, GgufTensor, GgufTensorType, ModelRefusal, Q1Matrix};

/// The tensor called `name`, of `block` when it is in one.
fn find<'a>(gguf: &Gguf<'a, '_>, block: Option<usize>, name: &str) -> Option<GgufTensor<'a>> {
    match block {
        None => gguf.tensor(name),
        Some(block) => gguf.tensor(BlockName::new(block, name)?.as_str()),
    }
}

/// A 1-bit table of the file, as the products and the lookup of tokens take
/// it. Its scales are not walked: the reading of the weights did it.
pub(super) fn table<'a>(
    gguf: &Gguf<'a, '_>,
    block: Option<usize>,
    name: &str,
) -> Option<Q1Matrix<'a>> {
    let tensor = find(gguf, block, name)?;
    let bytes = tensor.payload(GgufTensorType::Q1).ok()?;
    match *tensor.dims() {
        [cols, rows] => Q1Matrix::over_walked_scales(rows, cols, bytes).ok(),
        _ => None,
    }
}

/// The gains of a normalization, borrowed from the file.
pub(super) fn gains<'a>(
    gguf: &Gguf<'a, '_>,
    block: Option<usize>,
    name: &str,
) -> Option<Gains<'a>> {
    let tensor = find(gguf, block, name)?;
    tensor.payload(GgufTensorType::F32).ok().map(Gains::over)
}

impl ModelConfiguration {
    /// Every payload whole in the bytes given, then every scale and every
    /// gain finite. Each time the first tensor at fault is named, in the
    /// order of the table: a file cut short is refused before any weight is
    /// read.
    pub(super) fn check_payloads(&self, gguf: &Gguf<'_, '_>) -> Result<(), ModelRefusal> {
        self.each_tensor(gguf, |tensor, sort, block| match tensor.payload(sort.storage) {
            Ok(_) => Ok(()),
            Err(_) => Err(ModelRefusal::TensorTruncated { block, tensor: sort.name }),
        })?;
        self.each_tensor(gguf, |tensor, sort, block| {
            // The census has checked the storage and the dimensions, and the
            // payload was just found whole: only a value can be at fault.
            let mismatch = ModelRefusal::TensorMismatch { block, tensor: sort.name };
            let finite = match sort.storage {
                GgufTensorType::Q1 => match tensor.q1_matrix() {
                    Ok(_) => true,
                    Err(GgufError::Payload(Error::InvalidScale)) => false,
                    Err(_) => return Err(mismatch),
                },
                kind => match tensor.payload(kind) {
                    Ok(bytes) => Gains::over(bytes).all_finite(),
                    Err(_) => return Err(mismatch),
                },
            };
            if finite {
                Ok(())
            } else {
                Err(ModelRefusal::TensorNotFinite { block, tensor: sort.name })
            }
        })
    }

    /// Each tensor of the table in turn: the two outside the blocks, then
    /// block by block in the order that a block uses them.
    fn each_tensor(
        &self,
        gguf: &Gguf<'_, '_>,
        mut check: impl FnMut(&GgufTensor<'_>, &Sort, Option<usize>) -> Result<(), ModelRefusal>,
    ) -> Result<(), ModelRefusal> {
        let mut one = |block: Option<usize>, sort: &Sort| {
            let absent = ModelRefusal::TensorMismatch { block, tensor: sort.name };
            check(&find(gguf, block, sort.name).ok_or(absent)?, sort, block)
        };
        for sort in &self.outside_the_blocks() {
            one(None, sort)?;
        }
        let inside = self.in_a_block();
        for block in 0..self.shape.blocks {
            for sort in &inside {
                one(Some(block), sort)?;
            }
        }
        Ok(())
    }
}
