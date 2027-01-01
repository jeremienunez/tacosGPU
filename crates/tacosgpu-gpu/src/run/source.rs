//! Where a file holds the tensors of a model.
use tacosgpu_core::{Gguf, GgufTensorType};

/// Where a file holds a tensor, counted on 64 bits on every machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stored {
    /// Its first byte, from the start of the file.
    pub start: u64,
    /// Its length.
    pub bytes: u64,
    /// How its values are stored.
    pub kind: GgufTensorType,
}

/// What says where a file holds its tensors.
pub trait Source {
    /// Where it holds the tensor `name`.
    fn stored(&self, name: &str) -> Option<Stored>;
}

impl Source for Gguf<'_, '_> {
    fn stored(&self, name: &str) -> Option<Stored> {
        let tensor = self.tensor(name)?;
        let (start, bytes) = (tensor.file_offset() as u64, tensor.byte_len() as u64);
        Some(Stored { start, bytes, kind: tensor.kind() })
    }
}
