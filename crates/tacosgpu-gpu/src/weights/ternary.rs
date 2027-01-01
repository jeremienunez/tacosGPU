//! PTQ1_0: 128 values among -1, 0 and +1 in 26 bytes of base-3 digits, then their scale. The
//! card takes two bits for each value: is it positive, is it negative.
//!
//! The digits go by groups of bytes. In a group of `n`, digit `d` of byte `b` is the value of
//! column `b + n * d`: each rank of digits is a run of `n` columns. docs/HYBRID.md gives it all.
use super::Format;
use tacosgpu_core::{GgufTensorType, PTQ1_BYTES, PTQ1_WEIGHTS};

/// The format of a ternary table.
pub static TERNARY: Ternary = Ternary { signs: signs_of_every_byte() };

/// A block is 24 bytes of five digits, 2 bytes of four, then a scale on 16 bits.
pub struct Ternary {
    /// For each byte, one bit for each digit that is 1, then for each that is -1.
    signs: [[u8; 2]; BYTES],
}

/// The values of a byte.
const BYTES: usize = 256;
const DIGITS: usize = 5;
/// The bytes of each group, and the digits that they hold.
const GROUPS: [(usize, usize); 3] = [(16, DIGITS), (8, DIGITS), (2, 4)];
const SCALE: usize = 2;
/// The bytes of a plane of bits, one for each value.
const PLANE: usize = PTQ1_WEIGHTS / 8;

/// The digits of a byte come out one after the other: three times the byte leaves one above
/// its eight bits, and the rest of the digits in them.
const fn signs_of_every_byte() -> [[u8; 2]; BYTES] {
    let mut signs = [[0; 2]; BYTES];
    let mut byte = 0;
    while byte < BYTES {
        let (mut rest, mut digit) = (byte, 0);
        while digit < DIGITS {
            let tripled = rest * 3;
            match tripled / BYTES {
                2 => signs[byte][0] |= 1 << digit,
                0 => signs[byte][1] |= 1 << digit,
                _ => {}
            }
            rest = tripled % BYTES;
            digit += 1;
        }
        byte += 1;
    }
    signs
}

impl Ternary {
    /// The two planes of one block.
    fn planes_of(&self, block: &[u8]) -> [u128; 2] {
        let (mut planes, mut digits, mut column) = ([0; 2], block, 0);
        for (bytes, ranks) in GROUPS {
            let (group, rest) = digits.split_at(bytes);
            let mut runs = [[0_u32; DIGITS]; 2];
            for (at, &byte) in group.iter().enumerate() {
                for (run, signs) in runs.iter_mut().zip(self.signs[usize::from(byte)]) {
                    for (rank, run) in run.iter_mut().enumerate() {
                        *run |= u32::from(signs >> rank & 1) << at;
                    }
                }
            }
            for (plane, runs) in planes.iter_mut().zip(runs) {
                for (rank, run) in runs.into_iter().take(ranks).enumerate() {
                    *plane |= u128::from(run) << (column + bytes * rank);
                }
            }
            column += bytes * ranks;
            digits = rest;
        }
        planes
    }
}

impl Format for Ternary {
    fn kind(&self) -> GgufTensorType {
        GgufTensorType::Ptq1
    }

    fn values(&self) -> u64 {
        PTQ1_WEIGHTS as u64
    }

    fn block(&self) -> usize {
        PTQ1_BYTES
    }

    fn planes(&self) -> &'static [usize] {
        &[2 * PLANE, SCALE]
    }

    fn lay(&self, blocks: &[u8], planes: &mut [Vec<u8>]) {
        for block in blocks.chunks_exact(PTQ1_BYTES) {
            for plane in self.planes_of(block) {
                planes[0].extend_from_slice(&plane.to_le_bytes());
            }
            planes[1].extend_from_slice(&block[PTQ1_BYTES - SCALE..]);
        }
    }
}
