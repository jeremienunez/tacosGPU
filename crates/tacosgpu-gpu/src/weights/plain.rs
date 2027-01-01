//! 32-bit floats: the gains and the small rows of a model go to the card as the file has them.
use super::Format;
use tacosgpu_core::GgufTensorType;

/// The format of plain floats.
pub static PLAIN: Plain = Plain;

/// One float is a block.
pub struct Plain;

const FLOAT: usize = 4;

impl Format for Plain {
    fn kind(&self) -> GgufTensorType {
        GgufTensorType::F32
    }

    fn values(&self) -> u64 {
        1
    }

    fn block(&self) -> usize {
        FLOAT
    }

    fn planes(&self) -> &'static [usize] {
        &[FLOAT]
    }

    fn lay(&self, blocks: &[u8], planes: &mut [Vec<u8>]) {
        planes[0].extend_from_slice(blocks);
    }
}
