//! Numbers of 16 bits or less, several in a word of 32, the first in the low bits.
use super::half::Half;

const WORD: usize = u32::BITS as usize;
const HALF: usize = u16::BITS as usize;

/// How many words `count` numbers of `bits` bits take when they fill the last one.
pub(super) const fn words_for(count: usize, bits: usize) -> usize {
    count / (WORD / bits)
}

/// The number at place `at` of a row of numbers of `bits` bits. `bits` divides a word.
pub(super) fn bits_at(words: &[u32], at: usize, bits: usize) -> u32 {
    let in_a_word = WORD / bits;
    words[at / in_a_word] >> (at % in_a_word * bits) & (u32::MAX >> (WORD - bits))
}

pub(super) fn put_bits(words: &mut [u32], at: usize, bits: usize, number: u32) {
    let in_a_word = WORD / bits;
    let (shift, all) = (at % in_a_word * bits, u32::MAX >> (WORD - bits));
    let word = &mut words[at / in_a_word];
    *word = *word & !(all << shift) | number << shift;
}

/// The 16-bit number at place `at`, in 32 bits.
pub(super) fn half_at(words: &[u32], at: usize) -> f32 {
    Half::stored(bits_at(words, at, HALF)).value()
}

pub(super) fn put_half(words: &mut [u32], at: usize, value: f32) {
    put_bits(words, at, HALF, u32::from(Half::of(value).bits()));
}
