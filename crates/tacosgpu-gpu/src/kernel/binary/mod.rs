//! The kernels of the binary tables: one sign for each weight, one scale for each 128.
pub(super) mod activations;
mod embedding;
mod product;
mod table;

pub use activations::{Form, Pack};
pub use embedding::Embedding;
pub use product::{Goal, Product};
pub use table::Table;
