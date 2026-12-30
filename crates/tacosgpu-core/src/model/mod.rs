//! The configuration of a model: what its file fixes about the computation.
//!
//! The operators, the positions and the attention take their figures from
//! their caller. Here these figures are read in the directory of a dense
//! Qwen3 file, before any weight is read, and the directory is checked: it
//! must hold every tensor that a block computes with, stored as the engine
//! reads it, and nothing that the engine does not read. The keys, the
//! tensors and the refusals are listed in docs/CONFIGURATION.md.
//!
//! What each file of this folder holds:
//!
//! - `configuration`: `ModelConfiguration`, read once from a directory, and
//!   the two plans that it builds.
//! - `keys`: the keys that are read, each with its type, and the refusal of
//!   a key that is not read.
//! - `tensor_table`: the tensors that the file must hold, and what each must
//!   be.
//! - `census`: every tensor of the table found in the directory as the table
//!   says, and no other.
//!
//! Then the weights themselves, which docs/WEIGHTS.md describes:
//!
//! - `weights`: `ModelWeights`, the weights of a file, checked once and given
//!   as views.
//! - `block_weights`: `BlockWeights`, the 7 tables and the 4 gains of one
//!   block.
//! - `gains`: `Gains`, the gains of a normalization, read where the file
//!   stores them.
//! - `payloads`: the payload of each tensor of the table, found whole, then
//!   found finite, and given as the view that an operator reads.
mod block_weights;
mod census;
mod configuration;
mod gains;
mod keys;
mod payloads;
mod tensor_table;
mod weights;

pub use block_weights::BlockWeights;
pub(crate) use census::{block_tensor, expect};
pub use configuration::ModelConfiguration;
pub use gains::Gains;
pub(crate) use tensor_table::Sort;
pub use weights::ModelWeights;
