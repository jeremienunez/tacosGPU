//! Helpers shared by test files. What each file holds:
//!
//! - `qwen3_directory`: the directory of a small dense Qwen3 model, written
//!   in memory without tensor payloads, and the edits tests make to it.
//! - `operator_fixture`: reads the expected results of the row operators.
//!   `tests/operators.rs`, `tests/positions.rs` and `tests/attention.rs`
//!   include it by its path.
//! - `position_fixture`: reads the expected results of the embedding lookup
//!   and the rotary positions. `tests/positions.rs` and `tests/attention.rs`
//!   include it by its path.
//! - `attention_fixture`: reads the expected results of the grouped-query
//!   attention. `tests/attention.rs` includes it by its path.
//! - `configuration_record`: reads a record of configuration, builds the
//!   directory that it describes and writes the lines of a configuration.
//!   `tests/configuration.rs` and `tests/model_configuration.rs` include it
//!   by its path.
//! - `weights_record`: reads the record of the weights of the small model,
//!   builds its file with the payload of each tensor, and writes the lines
//!   of the views of some weights. `tests/weights.rs` and
//!   `tests/model_weights.rs` include it by its path.
//! - `block_record`: reads the record of what one block gives for the small
//!   model, whose file `weights_record` builds. `tests/block.rs` includes it
//!   by its path.
pub mod qwen3_directory;
