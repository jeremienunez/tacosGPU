//! The buffer that holds every row of a text but its keys and values.
use super::figures::Figures;
use super::tables::BLOCK;
use crate::kernel::WORD;
use crate::plan::sizes::{product, rounded, sum};
use crate::plan::PlanRefusal;

/// The words of a text before its tokens, and the one after them, as in `hybrid`.
const BEFORE: u64 = 4;
const AFTER: u64 = 1;
/// A block of 128 activations once packed: eight rows of bits, one of scales, one of sums.
const PACKED: u64 = 160;
/// What holds them: rows of four words.
const PLANE: u64 = 16;
/// The floats take a table of eight sums for each four values.
const TOGETHER: u64 = 4;
const SUMS: u64 = 8;
/// The scores that one group of the first choice compares.
pub const SCORES: u64 = 512;
/// What a head keeps after its shares: their sum, and the place where it stands.
const KEPT: u64 = 2;

/// The bytes of the arena for a context of `places` places.
pub fn bytes(figures: &Figures, places: u64) -> Result<u64, PlanRefusal> {
    let widest = figures.widest();
    let words = [sum([BEFORE, places, AFTER])?, figures.embedding, widest, figures.projected()];
    // The packed rows are read four words at once: they start at a multiple of these.
    let packed = rounded(product(&[sum(words)?, WORD])?, PLANE)?;
    let words = [
        product(&[widest / TOGETHER, SUMS])?,
        figures.vocabulary,
        figures.vocabulary.div_ceil(SCORES),
        product(&[figures.heads, sum([places, KEPT])?])?,
    ];
    sum([packed, widest / BLOCK * PACKED, product(&[sum(words)?, WORD])?])
}
