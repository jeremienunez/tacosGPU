//! The keys and values of a block kept in pages of 4 or of 2 bits: what keeps them, what reads
//! them and what codes them.
//!
//! The numbers are those of the pages of `tacosgpu_core`. The page that fills is kept in 16 bits,
//! with the first tokens of the text beside it; a full page is coded once, then read from its
//! codes for every token after it.
//!
//! - `pages`: what every kernel of this folder shares, and the words that it counts.
//! - `levels`: the constants that give a code its size.
//! - `keep`: the keys and values of a token, into the page that fills.
//! - `score`: the scores of the closed pages, then those of the page that fills.
//! - `gather`: what a head takes from the closed pages, then from the rest, and its gates.
//! - `close`: a full page, coded.
mod close;
mod gather;
mod keep;
mod levels;
mod pages;
mod score;

pub use close::{ClosePage, PageMean};
pub use gather::{GatherPages, LeaveOpen};
pub use keep::KeepHalf;
pub use pages::Pages;
pub use score::{ScoreOpen, ScorePages};

/// The tokens of a page, and those that stay in 16 bits at the start of a text.
pub const PAGE: u64 = 128;
pub const FIRST: u64 = 4;
/// The words of a vector of a shader.
const VECTOR: u64 = 4;

// The lengths that the shaders of the pages write for themselves.
/// The lanes of a group.
pub(super) const LANES: u64 = 128;
/// The bits of a word.
pub(super) const WORD_BITS: u64 = 32;
/// The words that a group shares about its piece: three, and one to spare.
pub(super) const PLAN: u64 = 4;
/// The vectors in which the lanes add their sums: four for each lane at most.
pub(super) const SHARED: u64 = 512;
/// The values of two lines of the longest head.
pub(super) const HELD: u64 = 512;
