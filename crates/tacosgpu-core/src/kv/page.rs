//! A closed page: the keys, or the values, of one head for 128 tokens, coded once.
use super::exact::wide;
use super::levels::KvLevels;
use super::mix::KvMix;
use super::words::{bits_at, half_at, put_bits, put_half, words_for};
use crate::elementary::sqrt_f32;
use crate::operators::all_finite;
use crate::Error;

/// How many tokens a page holds.
pub(super) const PAGE: usize = 128;
const HALF: usize = u16::BITS as usize;
/// What a page borrows to close, in rows of a head: its mean, a row apart from it, the same mixed.
const LINES: usize = 3;
/// Added to the mean square of a row, so that a row of zeros has a spread.
const FLOOR: f64 = 1e-30;

/// The shape of a closed page, for one head and one code.
///
/// Its words hold the mean of each number of the head over the page, then a scale for each row,
/// in 16 bits; then the codes of the rows. A row is read back as `back(scale * level) + mean`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KvPage {
    head: usize,
    levels: KvLevels,
}

impl KvPage {
    /// A head without numbers, with an odd count of them, or with more than the machine can
    /// count a page for, is refused (`InvalidShape`).
    pub fn new(head: usize, levels: KvLevels) -> Result<Self, Error> {
        let counted = head.checked_mul(PAGE * HALF).is_some();
        if head == 0 || head % 2 != 0 || !counted {
            return Err(Error::InvalidShape);
        }
        Ok(Self { head, levels })
    }

    pub const fn head(&self) -> usize {
        self.head
    }

    /// How many words of 32 bits a page takes.
    pub const fn words(&self) -> usize {
        self.codes() + words_for(PAGE * self.head, self.bits())
    }

    /// How many 32-bit values `close` borrows.
    pub const fn lines_len(&self) -> usize {
        LINES * self.head
    }

    const fn bits(&self) -> usize {
        self.levels.bits() as usize
    }

    /// Where the codes start.
    const fn codes(&self) -> usize {
        words_for(self.head + PAGE, HALF)
    }

    /// Code a page. `number` gives a number of a token, by the place of the token in the page,
    /// then its own in the head. `lines` is borrowed, `lines_len` values: what it holds is not
    /// read.
    ///
    /// Refused before anything is written: a mix for another head (`InvalidShape`), lines or
    /// words of another length (`InvalidLength`). A row that is not finite once it is mixed is
    /// refused too (`NonFiniteOutput`), and leaves the page half written.
    pub fn close(
        &self,
        number: impl Fn(usize, usize) -> f32,
        mix: &dyn KvMix,
        lines: &mut [f32],
        words: &mut [u32],
    ) -> Result<(), Error> {
        if mix.head() != self.head {
            return Err(Error::InvalidShape);
        }
        if lines.len() != self.lines_len() || words.len() != self.words() {
            return Err(Error::InvalidLength);
        }
        let (mean, rest) = lines.split_at_mut(self.head);
        let (apart, mixed) = rest.split_at_mut(self.head);
        for (at, mean) in mean.iter_mut().enumerate() {
            let sum = (0..PAGE).fold(0.0, |sum, token| sum + f64::from(number(token, at)));
            put_half(words, at, (sum / PAGE as f64) as f32);
            *mean = half_at(words, at);
        }
        for token in 0..PAGE {
            for (at, (apart, mean)) in apart.iter_mut().zip(&*mean).enumerate() {
                *apart = number(token, at) - mean;
            }
            mix.mix(apart, mixed);
            if !all_finite(mixed) {
                return Err(Error::NonFiniteOutput);
            }
            self.code(token, mixed, words);
        }
        Ok(())
    }

    /// Write the codes of a row, and the scale that brings their levels nearest to it.
    fn code(&self, token: usize, mixed: &[f32], words: &mut [u32]) {
        let square = wide(mixed.iter().map(|&number| (number, number)));
        let spread = sqrt_f32((square / self.head as f64 + FLOOR) as f32);
        let start = self.codes();
        for (at, &number) in mixed.iter().enumerate() {
            let code = self.levels.code(number, spread);
            put_bits(&mut words[start..], token * self.head + at, self.bits(), code);
        }
        let along = wide(self.row(words, token).zip(mixed.iter().copied()));
        let levels = wide(self.row(words, token).map(|level| (level, level)));
        put_half(words, self.head + token, (along / levels) as f32);
    }

    /// The mean of each number of the head over the page.
    pub(super) fn mean<'w>(&self, words: &'w [u32]) -> impl Iterator<Item = f32> + 'w {
        (0..self.head).map(move |at| half_at(words, at))
    }

    pub(super) fn scale(&self, words: &[u32], token: usize) -> f32 {
        half_at(words, self.head + token)
    }

    /// The level at place `at` of the row of a token, for a scale of one.
    pub(super) fn level(&self, words: &[u32], token: usize, at: usize) -> f32 {
        let place = token * self.head + at;
        self.levels.value(bits_at(&words[self.codes()..], place, self.bits()))
    }

    fn row<'w>(&self, words: &'w [u32], token: usize) -> impl Iterator<Item = f32> + 'w {
        let page = *self;
        (0..page.head).map(move |at| page.level(words, token, at))
    }
}
