//! The combining marks: the characters that the cut of a hybrid file reads
//! with the letters.
//!
//! The reference runtime holds them in the table of its letters and its
//! numbers: the marks of Unicode 15.1.0, 2,450 code points in 310 runs.
//! `scripts/reference_marks.py` writes the table from
//! fixtures/hybrid/character_marks.tsv: four bytes for each run, the runs in
//! order. docs/TOKENIZER.md describes it.

/// The bytes of a run: a 32-bit number, low byte first.
const RUN: usize = 4;
/// A run is its first code point times this, plus how many code points
/// follow the first one.
const FOLLOWERS: u32 = 256;

static TABLE: &[u8; 1240] = include_bytes!("mark_table.bin");

/// The run at a place of the table; past its end, a run that no code point
/// reaches.
fn run(place: usize) -> u32 {
    let stored = place.checked_mul(RUN).and_then(|start| TABLE.get(start..start + RUN));
    stored.map_or(u32::MAX, |run| u32::from_le_bytes([run[0], run[1], run[2], run[3]]))
}

/// Whether a code point is a combining mark.
pub(super) fn is_mark(point: u32) -> bool {
    // How many runs start at this code point or before it.
    let (mut before, mut end) = (0, TABLE.len() / RUN);
    while before < end {
        let middle = before + (end - before) / 2;
        if run(middle) / FOLLOWERS <= point {
            before = middle + 1;
        } else {
            end = middle;
        }
    }
    before.checked_sub(1).map(run).is_some_and(|last| point - last / FOLLOWERS <= last % FOLLOWERS)
}
