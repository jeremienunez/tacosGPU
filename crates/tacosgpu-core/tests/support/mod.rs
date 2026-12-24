//! Helpers shared by test files. What each file holds:
//!
//! - `qwen3_directory`: the directory of a small dense Qwen3 model, written
//!   in memory without tensor payloads, and the edits tests make to it.
//! - `operator_fixture`: reads the expected results of the row operators.
//!   `tests/operators.rs` includes it by its path: no other test needs it.
pub mod qwen3_directory;
