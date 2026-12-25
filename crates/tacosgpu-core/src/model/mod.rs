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
mod census;
mod configuration;
mod keys;
mod tensor_table;

pub use configuration::ModelConfiguration;
