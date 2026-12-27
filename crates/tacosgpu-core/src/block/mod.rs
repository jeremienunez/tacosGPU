//! One token through one block, and the scores of the output.
//!
//! A block takes the state of a token, normalizes it, makes its queries, its
//! key and its value, turns queries and key by the position of the token,
//! mixes the values of the tokens that it sees, and adds the result to the
//! state; then it normalizes the state again, passes it through the
//! feed-forward layer, and adds that too. After the last block, the state is
//! normalized once more and multiplied by the table of tokens: one score per
//! token of the vocabulary.
//!
//! Every step is an operator of the earlier folders, in the order of the
//! reference runtime. Nothing is allocated: the caller owns the state, the
//! rows of keys and values, and one working row. The definitions, operation
//! for operation, are in docs/BLOCK.md.
//!
//! What each file of this folder holds:
//!
//! - `working`: the working row of a block, how long it is and the rows that
//!   it is cut into.
//! - `advance`: one token through one block.
//! - `scores`: the scores of the output, from the last state of a token.
//! - `projection`: per-request projection strategy and scalar default.
mod advance;
pub(crate) mod projection;
mod scores;
mod working;
