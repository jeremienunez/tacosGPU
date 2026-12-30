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
//!   model, whose file `weights_record` builds. `tests/block.rs`,
//!   `tests/model_block.rs` and `tests/model_session.rs` include it by its
//!   path.
//! - `session_record`: reads the record of what the tokens of two texts
//!   give through every block of the small model, whose file
//!   `weights_record` builds. `tests/session.rs` and
//!   `tests/session_allocation.rs` include it by its path.
//! - `vocabulary_record`: reads the record of the small vocabulary, builds
//!   its file, and reads the records of the tokens that the reference
//!   runtime gives. `tests/tokenizer.rs`, `tests/tokenizer_refusals.rs` and
//!   `tests/model_tokenizer.rs` include it by its path.
//! - `crowded_index`: vocabularies made to crowd one place of an index of
//!   the tokenizer. `tests/tokenizer_refusals.rs` includes it by its path.
//! - `token_calls`: the calls that the tests of the tokenizer make, each
//!   counted with no row and then written in a row of that length.
//!   `tests/tokenizer.rs` and `tests/model_tokenizer.rs` include it by its
//!   path.
//! - `piece_record`: reads the record of where the reference runtime ends
//!   each piece of a text, and gives the ends that the engine finds.
//!   `tests/pieces.rs`, `tests/pieces_allocation.rs` and
//!   `tests/pieces_campaign.rs` include it by its path.
//! - `conversation_record`: builds the file of the small vocabulary made for
//!   conversations, reads the records of what the reference runtime writes
//!   for fixed conversations, and makes the calls that write one.
//!   `tests/conversation.rs`, `tests/text.rs`, `tests/text_allocation.rs`
//!   and `tests/model_text.rs` include it by its path.
//! - `hybrid_record`: reads a record of hybrid configuration, builds the
//!   directory that it describes, rebuilds it with other blocks, and writes
//!   the lines of a configuration. `tests/hybrid_configuration.rs` includes
//!   it by its path.
//! - `ternary`: writes ternary tables as the format defines them, with no
//!   code of the crate, and reads the named bounds. `tests/ptq1.rs`,
//!   `tests/gguf.rs` and `tests/hadamard.rs` include it by its path.
pub mod qwen3_directory;
