//! Rotary positions: what a model fixes about them, and the table of one
//! position.
//!
//! A query or a key carries the position of its token as a rotation: its
//! values are turned two by two, each pair by its own angle. The angle of a
//! pair grows with the position, fast for the first pairs and slowly for the
//! last. The definitions, operation for operation, are in docs/POSITIONS.md.
//!
//! What each file of this folder holds:
//!
//! - `plan`: `RotaryPositions`, built once from what a model declares.
//! - `extension`: for a model that extends its positions past its trained
//!   context (YaRN), the pairs where the speed changes and the magnitude.
//! - `table`: the cosine and the sine of each pair at one position.
//!
//! The rotation itself is an operator on rows: `operators/rotation`.
mod extension;
mod plan;
mod table;

pub use plan::{RotaryPositions, RotaryScaling};
