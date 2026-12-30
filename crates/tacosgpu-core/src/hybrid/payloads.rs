//! The payload of each tensor of a hybrid file: found whole, then found
//! finite, and given as the view that an operator reads.
use super::configuration::HybridConfiguration;
use crate::memory::BlockName;
use crate::mixer::Floats;
use crate::model::Sort;
use crate::Ptq1Matrix;
use crate::{BlockKind, Error, Gguf, GgufError, GgufTensor, GgufTensorType, ModelRefusal};

fn find<'a>(gguf: &Gguf<'a, '_>, block: Option<usize>, name: &str) -> Option<GgufTensor<'a>> {
    match block {
        None => gguf.tensor(name),
        Some(block) => gguf.tensor(BlockName::new(block, name)?.as_str()),
    }
}

/// A ternary table whose scales were read when the weights were bound.
pub(super) fn table<'a>(
    gguf: &Gguf<'a, '_>,
    block: Option<usize>,
    name: &str,
) -> Option<Ptq1Matrix<'a>> {
    let tensor = find(gguf, block, name)?;
    let bytes = tensor.payload(GgufTensorType::Ptq1).ok()?;
    match *tensor.dims() {
        [cols, rows] => Ptq1Matrix::over_walked_scales(rows, cols, bytes),
        _ => None,
    }
}

/// 32-bit values that were found finite when the weights were bound.
pub(super) fn floats<'a>(
    gguf: &Gguf<'a, '_>,
    block: Option<usize>,
    name: &str,
) -> Option<Floats<'a>> {
    let tensor = find(gguf, block, name)?;
    Floats::over_found_finite(tensor.payload(GgufTensorType::F32).ok()?)
}

impl HybridConfiguration<'_> {
    /// Every tensor of the table holds its whole payload (`TensorTruncated`),
    /// then no scale and no 32-bit value is infinite or NaN
    /// (`TensorNotFinite`): the first tensor at fault, in the order of the
    /// table, is named.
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
                GgufTensorType::Ptq1 => match tensor.ptq1_matrix() {
                    Ok(_) => true,
                    Err(GgufError::Payload(Error::InvalidScale)) => false,
                    Err(_) => return Err(mismatch),
                },
                kind => match tensor.payload(kind).map(Floats::new) {
                    Ok(Ok(_)) => true,
                    Ok(Err(Error::InvalidScale)) => false,
                    _ => return Err(mismatch),
                },
            };
            if finite {
                Ok(())
            } else {
                Err(ModelRefusal::TensorNotFinite { block, tensor: sort.name })
            }
        })
    }

    fn each_tensor(
        &self,
        gguf: &Gguf<'_, '_>,
        mut check: impl FnMut(&GgufTensor<'_>, &Sort, Option<usize>) -> Result<(), ModelRefusal>,
    ) -> Result<(), ModelRefusal> {
        let mut one = |block: Option<usize>, sort: &Sort| {
            let absent = ModelRefusal::TensorMismatch { block, tensor: sort.name };
            check(&find(gguf, block, sort.name).ok_or(absent)?, sort, block)
        };
        let (outside, held) = self.outside_the_blocks();
        outside.iter().take(held).try_for_each(|sort| one(None, sort))?;
        for block in 0..self.shape.blocks() {
            match self.block_kind(block) {
                Some(BlockKind::Recurrent) => {
                    self.recurrent_block().iter().try_for_each(|sort| one(Some(block), sort))?
                }
                _ => self.attention_block().iter().try_for_each(|sort| one(Some(block), sort))?,
            }
        }
        Ok(())
    }
}
