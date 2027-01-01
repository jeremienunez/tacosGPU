//! Q1_0: 128 signs and their scale. The card reads the signs of a table together, then its
//! scales.
use super::Format;
use tacosgpu_core::{GgufTensorType, Q1_BYTES, Q1_WEIGHTS};

/// The format of a binary table.
pub static BINARY: Binary = Binary;

/// A block is a scale on 16 bits, then one bit for each value.
pub struct Binary;

const SCALE: usize = 2;

impl Format for Binary {
    fn kind(&self) -> GgufTensorType {
        GgufTensorType::Q1
    }

    fn values(&self) -> u64 {
        Q1_WEIGHTS as u64
    }

    fn block(&self) -> usize {
        Q1_BYTES
    }

    fn planes(&self) -> &'static [usize] {
        &[Q1_BYTES - SCALE, SCALE]
    }

    fn lay(&self, blocks: &[u8], planes: &mut [Vec<u8>]) {
        for block in blocks.chunks_exact(Q1_BYTES) {
            let (scale, signs) = block.split_at(SCALE);
            planes[0].extend_from_slice(signs);
            planes[1].extend_from_slice(scale);
        }
    }
}
