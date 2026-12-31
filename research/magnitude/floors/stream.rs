//! The machine line: bytes a second read from memory that no cache holds.
use std::hint::black_box;

/// Bytes shared out between the threads of a team, far more than the caches hold.
const TOTAL: usize = 2 << 30;

/// The words one thread of a team reads. It writes them itself, in one pass.
pub(super) fn slice(threads: usize, thread: usize) -> Vec<u64> {
    (0..(TOTAL / 8 / threads) as u64).map(|word| word ^ thread as u64).collect()
}

/// One pass over a slice: every word is read once and added up.
pub(super) fn read(slice: &[u64]) {
    black_box(slice.iter().fold(0u64, |sum, &word| sum.wrapping_add(word)));
}

/// Bytes a whole team reads in one pass.
pub(super) fn bytes(threads: usize) -> usize {
    TOTAL / 8 / threads * 8 * threads
}
