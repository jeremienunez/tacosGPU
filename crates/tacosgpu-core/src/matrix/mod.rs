//! Synthetic packed matrices and their matrix-vector products.
//!
//! Experimental internal formats, not GGUF identifiers: one or two bits per
//! weight, each row on a byte boundary, one scale per group of 32 weights.
//! The contract is in docs/FORMAT.md.
//!
//! What each file of this folder holds:
//!
//! - `format`: the two formats, how one weight is read, the size of a group.
//! - `activation_block`: 32 int8 activations as bit planes, for the
//!   popcount product.
//! - `packed_matrix`: the borrowed matrix and the validation of its bytes
//!   and scales.
//! - `scalar_products`: the F32 reference product and the exact int8
//!   reference.
//! - `popcount_product`: the portable bit-plane product.
mod activation_block;
mod format;
mod packed_matrix;
mod popcount_product;
mod scalar_products;

pub use activation_block::ActivationBlock;
pub use format::{Format, GROUP_SIZE};
pub use packed_matrix::PackedMatrix;
