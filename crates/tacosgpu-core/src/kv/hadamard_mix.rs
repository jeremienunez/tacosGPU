//! The mix of a head that no file gives: signs, then the matrix of Walsh-Hadamard.
use super::mix::KvMix;
use crate::operators::{fold_f32, unfold_f32, SignRow};
use crate::Error;

/// How many signs a word holds.
const WORD: usize = u32::BITS as usize;
/// The signs of `numpy.random.default_rng(11).choice([-1, 1], d)`, those of the trial that judged
/// the format, one bit each from the low bit of the first word: a bit of one is a minus. A head
/// of `d` numbers takes the first `d`.
const MINUS_BITS: [u32; 8] = [
    0x6960_a78b,
    0xa822_9c05,
    0xa1be_8cf3,
    0xf7bb_5e37,
    0xe63a_9868,
    0x156b_8a97,
    0xacb9_1b30,
    0xf74b_dbd2,
];
/// The most numbers of a head that has its signs.
const LONGEST: usize = MINUS_BITS.len() * WORD;
/// A sign as `SignRow` reads it: a whole number of 32 bits, low byte first.
const PLUS: [u8; 4] = 1_i32.to_le_bytes();
const MINUS: [u8; 4] = (-1_i32).to_le_bytes();
static SIGNS: [[u8; 4]; LONGEST] = signs();

const fn signs() -> [[u8; 4]; LONGEST] {
    let mut signs = [PLUS; LONGEST];
    let mut at = 0;
    while at < LONGEST {
        if MINUS_BITS[at / WORD] >> (at % WORD) & 1 != 0 {
            signs[at] = MINUS;
        }
        at += 1;
    }
    signs
}

/// `fold_f32` or `unfold_f32`.
type Transform = fn(&mut [f32], Option<SignRow<'_>>, usize) -> Result<(), Error>;

/// Each number of a head takes its sign, then the normalized matrix of Walsh-Hadamard turns the
/// head: an orthogonal change of axes, so what mixes a row turns a query.
///
/// A row that the transform refuses, with an infinite or NaN number or of another length, comes
/// out as NaN everywhere: nothing that is not finite goes through, and a page refuses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HadamardMix {
    signs: SignRow<'static>,
}

impl HadamardMix {
    /// A head is a power of 2 of at most 256 numbers: another size is refused (`InvalidShape`).
    pub fn new(head: usize) -> Result<Self, Error> {
        if !head.is_power_of_two() || head > LONGEST {
            return Err(Error::InvalidShape);
        }
        SignRow::new(SIGNS[..head].as_flattened()).map(|signs| Self { signs })
    }

    /// The signs of a head, each one or minus one, for an engine that lays them elsewhere.
    pub fn signs(&self) -> impl Iterator<Item = f32> + Clone {
        let signs = SIGNS[..self.signs.len()].iter();
        signs.map(|&sign| i32::from_le_bytes(sign) as f32)
    }

    fn apply(&self, transform: Transform, from: &[f32], into: &mut [f32]) {
        if from.len() == into.len() {
            into.copy_from_slice(from);
            if transform(into, Some(self.signs), self.signs.len()).is_ok() {
                return;
            }
        }
        into.fill(f32::NAN);
    }
}

impl KvMix for HadamardMix {
    fn head(&self) -> usize {
        self.signs.len()
    }

    fn mix(&self, row: &[f32], mixed: &mut [f32]) {
        self.apply(fold_f32, row, mixed);
    }

    fn back(&self, mixed: &[f32], row: &mut [f32]) {
        self.apply(unfold_f32, mixed, row);
    }

    fn turn(&self, query: &[f32], turned: &mut [f32]) {
        self.mix(query, turned);
    }
}
