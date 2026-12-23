//! Bounded, borrowed reader for the directory of a little-endian GGUF v3 file.
//!
//! One forward pass validates the header, every metadata pair and every tensor
//! entry with checked arithmetic. Nothing is copied or allocated: the caller
//! lends the file bytes and an index holding one `usize` per metadata pair and
//! per tensor. The accepted subset, the limits and the order in which errors
//! are reported are described in docs/GGUF.md.
//!
//! What each file of this folder holds:
//!
//! - `limits`: the sizes the format fixes and the ceilings the caller chooses.
//! - `error`: every reason a file is refused.
//! - `byte_reader`: reading numbers and text without going past the end.
//! - `metadata_value`: the kinds of metadata values and how one is read.
//! - `metadata_array`: metadata lists, left in place in the file.
//! - `tensor_type`: how tensors are stored and how many bytes they take.
//! - `tensor_entry`: one line of the tensor directory.
//! - `tensor`: one validated tensor and its payload.
//! - `name_index`: names kept in order, to refuse duplicates and to search.
//! - `directory`: the validation of a whole directory.
//! - `lookup`: the questions a validated directory answers.
mod byte_reader;
mod directory;
mod error;
mod limits;
mod lookup;
mod metadata_array;
mod metadata_value;
mod name_index;
mod tensor;
mod tensor_entry;
mod tensor_type;

pub use directory::Gguf;
pub use error::GgufError;
pub use limits::{
    GgufLimits, GGUF_DEFAULT_ALIGNMENT, GGUF_MAX_KEY_BYTES, GGUF_MAX_NAME_BYTES, GGUF_MAX_RANK,
    GGUF_VERSION,
};
pub use lookup::{GgufMetadata, GgufTensors};
pub use metadata_array::{GgufArray, GgufStrings};
pub use metadata_value::{GgufType, GgufValue};
pub use tensor::GgufTensor;
pub use tensor_type::GgufTensorType;
