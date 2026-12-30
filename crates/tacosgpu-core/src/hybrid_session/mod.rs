//! A text through a hybrid model, one token at a time.
//!
//! A session keeps what each block remembers of a text: the rows that a
//! recurrent block reads again and its square memories, the keys and the
//! values of a block of attention. It runs under one activation rule from its
//! first token to its last. docs/HYBRID.md gives the lengths, the order of
//! the refusals and what a failure leaves.
//!
//! What each file of this folder holds:
//!
//! - `session`: `HybridSession`, the memory of a text and its rule.
//! - `advance`: one token through every block, then the output scores.
//! - `greedy`: `HybridGreedy`, which chooses the tokens of a text and stops.
mod advance;
mod greedy;
mod session;

pub use greedy::{GreedyRequest, HybridGreedy};
pub use session::HybridSession;
