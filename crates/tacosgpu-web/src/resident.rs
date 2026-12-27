//! One pinned Bonsai model on one device. See tests/resident.rs for
//! an independent inventory from the reference GGUF directory.
use tacosgpu_core::{Q1_BYTES, Q1_WEIGHTS};

const EMBEDDING: u32 = 2048;
const EXPANDED: u32 = 6144;
const VOCABULARY: u32 = 151_669;
const STRIDE: u32 = EMBEDDING / Q1_WEIGHTS as u32 * Q1_BYTES as u32;
// Q and O are square. K and V each have 1024 rows. Down is the
// transpose shape of gate and up. The token table is the output head.
const BLOCK: u32 = (2 * EMBEDDING + 2 * 1024 + 3 * EXPANDED) * STRIDE;
pub const INPUT_BYTES: u32 = 4 * EXPANDED;
pub const OUTPUT_BYTES: u32 = 4 * VOCABULARY;
pub const GPU_BYTES: u32 = 28 * BLOCK + VOCABULARY * STRIDE + INPUT_BYTES + 2 * OUTPUT_BYTES;

/// Rows per dispatch of the head, or zero to decline the device.
/// One whole block matrix must fit. Its largest byte size exceeds
/// the three scratch buffers individually. All strides align to 4.
pub fn head_rows(binding: u32, groups: u32, budget: u32) -> u32 {
    if budget < GPU_BYTES || groups < EXPANDED || binding < EXPANDED * STRIDE {
        return 0;
    }
    groups.min(binding / STRIDE).min(VOCABULARY)
}
