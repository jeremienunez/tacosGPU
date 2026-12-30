//! Where the digits of a PTQ1_0 block are, and what each byte holds.
use super::PTQ1_WEIGHTS;

/// The bytes of a block that hold digits; the two that follow hold the scale.
pub(super) const PLACES: usize = 26;
/// How many values a byte takes: the sums of a place, one for each.
pub(super) const BYTE_VALUES: usize = 256;
const DIGITS: usize = 5;
const BASE: u16 = 3;

/// The five base-3 digits of each byte, less one: -1, 0 or +1. Digit `n` of the byte `B`
/// is `((B * 3^n mod 256) * 3) >> 8`, as the reference runtime reads it: every byte has
/// five digits, the 13 that the format never writes too.
pub(super) const TRITS: [[i8; DIGITS]; BYTE_VALUES] = trits();

const fn trits() -> [[i8; DIGITS]; BYTE_VALUES] {
    let mut table = [[0; DIGITS]; BYTE_VALUES];
    let mut byte = 0;
    while byte < BYTE_VALUES {
        let mut rest = byte as u8;
        let mut n = 0;
        while n < DIGITS {
            table[byte][n] = ((rest as u16 * BASE) >> 8) as i8 - 1;
            rest = rest.wrapping_mul(BASE as u8);
            n += 1;
        }
        byte += 1;
    }
    table
}

/// The runs of bytes of a block, in their order: how many bytes, and the digits of each.
const STAGES: [(usize, usize); 3] = [(16, DIGITS), (8, DIGITS), (2, DIGITS - 1)];

/// For the byte at each place: the digits that it holds, the column of its first one and
/// the columns between two of them. The bytes of a run hold the same digit of consecutive
/// columns, so two digits of a byte are as far apart as the run is long, and a run starts
/// at the column where the one before it ends.
const SPOTS: [(usize, usize, usize); PLACES] = spots();

const fn spots() -> [(usize, usize, usize); PLACES] {
    let mut table = [(0, 0, 0); PLACES];
    let (mut stage, mut place, mut column) = (0, 0, 0);
    while stage < STAGES.len() {
        let (bytes, digits) = STAGES[stage];
        let mut byte = 0;
        while byte < bytes {
            table[place] = (digits, column + byte, bytes);
            place += 1;
            byte += 1;
        }
        column += bytes * digits;
        stage += 1;
    }
    table
}

/// The digits that the byte at `place` holds, the column of its first one and the columns
/// between two of them: 16 bytes of five digits, 8 of five, then 2 of four.
pub(super) const fn spot(place: usize) -> (usize, usize, usize) {
    SPOTS[place]
}

/// The 128 digits of a block, less one, each at its column.
pub(super) fn unpack(block: &[u8]) -> [i8; PTQ1_WEIGHTS] {
    let mut out = [0; PTQ1_WEIGHTS];
    for (place, &byte) in block[..PLACES].iter().enumerate() {
        let (digits, first, between) = spot(place);
        for (n, &trit) in TRITS[usize::from(byte)][..digits].iter().enumerate() {
            out[first + between * n] = trit;
        }
    }
    out
}
