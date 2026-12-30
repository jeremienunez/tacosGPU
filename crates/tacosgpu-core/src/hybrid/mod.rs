//! The configuration of a hybrid model: what its file fixes about the computation.
//!
//! A hybrid file alternates recurrent blocks and blocks of attention, stores
//! its matrices as ternary tables and folds a rotation into them. Its figures
//! are read here in its directory, before any weight is read, and the
//! directory is checked: it must hold every tensor that a block of each kind
//! computes with, stored as the engine reads it, name every rotated table,
//! give the signs of every width, and hold nothing that the engine does not
//! read. The keys, the tensors, the lengths and the refusals are listed in
//! docs/HYBRID.md.
//!
//! What each file of this folder holds:
//!
//! - `configuration`: `HybridConfiguration`, read once from a directory.
//! - `keys`: the keys of the model family, each with its type, and the
//!   refusal of a key that is not read.
//! - `shape`: the figures of a model and of its recurrent blocks, and the
//!   kind of each block.
//! - `positions`: `TextPositions`, the table of the position of a text token.
//! - `rotation`: `Rotation`, the keys of the rotation.
//! - `signs`: the signs of each width, held against the rotated tables.
//! - `names`: the list of the rotated tables against the tensors of the file.
//! - `tensor_table`: the tensors that the file must hold, by kind of block.
//! - `census`: every tensor of the table found in the directory, and no other.
//! - `lengths`: how long the memory of a session and the working row are.
//! - `payloads`: the payload of each tensor, found whole and finite once.
//! - `weights`: `HybridWeights`, the tensors of a file given as views.
//! - `stops`: `StopTokens`, the tokens that end a generation.
mod census;
mod configuration;
mod keys;
mod lengths;
mod names;
mod payloads;
mod positions;
mod rotation;
mod shape;
mod signs;
mod stops;
mod tensor_table;
mod weights;

pub use configuration::HybridConfiguration;
pub use positions::TextPositions;
pub use rotation::Rotation;
pub use shape::{BlockKind, HybridShape, RecurrentShape};
pub use stops::StopTokens;
pub use weights::HybridWeights;
