//! The weights of a file, as a card takes them.
//!
//! A tensor is a row of blocks. Its format says what a block is in the file, and what it
//! gives on the card: a part of each of its planes, where one block follows another. A file
//! is never held whole, so a format lays any number of blocks at a time. To add a format,
//! add its type here and name it where a model lays its tables.
mod binary;
mod landing;
mod plain;
mod ternary;

pub use binary::BINARY;
pub use landing::{Landing, Spot};
pub use plain::PLAIN;
pub use ternary::TERNARY;

use core::fmt;
use tacosgpu_core::GgufTensorType;

/// How the values of a tensor are stored in a file, and laid on a card.
pub trait Format: Sync {
    /// The type that a file gives to these tensors.
    fn kind(&self) -> GgufTensorType;

    /// The values of one block.
    fn values(&self) -> u64;

    /// The bytes of one block in the file.
    fn block(&self) -> usize;

    /// The bytes that one block gives to each plane.
    fn planes(&self) -> &'static [usize];

    /// Lay whole blocks: each plane receives what they give it, one block after the other.
    fn lay(&self, blocks: &[u8], planes: &mut [Vec<u8>]);
}

/// A file has one format for each type of tensor.
impl PartialEq for dyn Format {
    fn eq(&self, other: &Self) -> bool {
        self.kind() == other.kind()
    }
}

impl fmt::Debug for dyn Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.kind().fmt(f)
    }
}
