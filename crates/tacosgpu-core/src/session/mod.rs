//! The tokens of a text through every block, and what each block keeps of them.
//!
//! A block needs, for the token that it works on, the key and the value of
//! every token that came before in the text. Here these keys and these values
//! are kept, for every block, in rows that the caller lends: the cache.
//! Their length states how many tokens it can hold, its context, and that
//! length is known before anything is lent. One call takes a token through
//! every block: the token reads what the cache holds and adds its own key and
//! value to it.
//!
//! A cache that is full refuses the next token and says so. Nothing is
//! dropped and nothing slides: what to do with a text that is too long is
//! the caller's decision. Nothing is allocated. The definitions are in
//! docs/SESSION.md.
//!
//! What each file of this folder holds:
//!
//! - `cache`: `KvCache`, the keys and the values of the tokens of a text, cut
//!   in rows of the caller.
//! - `length`: how long these rows are, for a context and a format.
//! - `advance`: one token through every block.
//! - `choice`: the token of highest score, and what a step gives.
//! - `greedy`: open a stream, then choose and feed back one token, or return the
//!   reason for stopping.
mod advance;
mod cache;
mod choice;
mod greedy;
mod length;

pub use cache::KvCache;
pub use choice::{greedy_token, GenerationStep};
pub use greedy::Greedy;
