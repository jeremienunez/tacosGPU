//! What the processor makes of the words that a card keeps in pages: a page once closed, the
//! scores of its tokens, and what the attention takes from them.
//!
//! The closed pages are read by the processor's own reading. Their codes are made again here, as
//! the processor makes them, from the means that the card wrote: a card may round a mean either
//! way.
use tacosgpu_core::{ClosedPages, HadamardMix, KvLevels, KvMix, KvPage};

/// The tokens of a page, and those of a text that stay in 16 bits beside the pages.
pub const PAGE: usize = 128;
pub const FIRST: usize = 4;
/// A step of 16 bits by the size of a number, and the smallest normal one: a card may round
/// either way, and may make a smaller number zero.
const STEP: f64 = 1.0 / 1024.0;
const SMALLEST: f64 = 1.0 / 16384.0;
/// How close to a cut a number must be for its code to be the neighbouring one.
const NEAR: f32 = 1e-5;
/// Added to the mean square of a line, as the processor adds it.
const FLOOR: f64 = 1e-30;

/// How a card keeps a block of attention.
#[derive(Debug, Clone, Copy)]
pub struct Shape {
    pub head: usize,
    pub heads: usize,
    pub kv_heads: usize,
    pub levels: KvLevels,
    pub scale: f32,
}

/// What one block has kept: the page that fills with the first tokens, and a piece of closed
/// pages.
#[derive(Debug, Default, Clone)]
pub struct Block {
    pub open: Vec<u32>,
    pub closed: Vec<u32>,
}

/// The number that 16 bits hold, the subnormal ones too.
fn half(bits: u32) -> f32 {
    let (sign, exponent, fraction) = (bits >> 15 & 1, bits >> 10 & 31, bits & 1023);
    let size = match exponent {
        0 => fraction as f32 / (1 << 24) as f32,
        _ => f32::from_bits((exponent + 112) << 23 | fraction << 13),
    };
    f32::from_bits(size.to_bits() | sign << 31)
}

/// The number at place `at` of numbers that go two to a word, the first in the low bits.
pub fn number(words: &[u32], at: usize) -> f32 {
    half(words[at / 2] >> (16 * (at % 2)))
}

/// Whether `found`, read from 16 bits, is `wanted` by one of the roundings of a card.
pub fn kept(found: f32, wanted: f64) -> bool {
    (f64::from(found) - wanted).abs() <= wanted.abs() * STEP + SMALLEST
}

/// A word of two numbers without the subnormal ones, which the processor never writes.
fn flushed(word: u32) -> u32 {
    let keep = |half: u32| if half & 0x7c00 == 0 { 0 } else { half };
    keep(word & 0xffff) | keep(word >> 16) << 16
}

impl Shape {
    fn page(&self) -> KvPage {
        KvPage::new(self.head, self.levels).expect("a page")
    }

    /// The words of a piece from one page to the next: the keys of every head, then the values.
    fn stride(&self) -> usize {
        2 * self.kv_heads * self.page().words()
    }

    /// The words of line `line` of the page that fills, for the head `kv`.
    pub fn line<'w>(&self, open: &'w [u32], line: usize, kv: usize) -> &'w [u32] {
        &open[(line * self.kv_heads + kv) * (self.head / 2)..][..self.head / 2]
    }

    /// The line of `open` that a token with `closed` pages reads for this place, in the keys
    /// (`side` 0) or the values (`side` 1). `None`: the place is read from its closed page.
    fn open_line(closed: usize, place: usize, side: usize) -> Option<usize> {
        if place >= closed * PAGE {
            Some(side * PAGE + place - closed * PAGE)
        } else {
            (place < FIRST).then(|| 2 * PAGE + side * FIRST + place)
        }
    }

    /// The first `pages` closed pages of the head of rank `rank`, keys then values, as the
    /// processor reads them.
    fn pages_of(&self, closed: &[u32], pages: usize, rank: usize) -> Vec<u32> {
        let own = self.page().words();
        let header = (self.head + PAGE) / 2;
        let words = &closed[rank * own..(pages - 1) * self.stride() + (rank + 1) * own];
        let read = |(at, &word): (usize, &u32)| match at % own < header {
            true => flushed(word),
            false => word,
        };
        words.iter().enumerate().map(read).collect()
    }

    /// The score of each place up to `token`, for a head of queries that looks at the head of
    /// keys `kv`.
    pub fn scores(&self, block: &Block, token: usize, kv: usize, query: &[f32]) -> Vec<f32> {
        let closed = token / PAGE;
        let mut scores = vec![0.0; token + 1];
        if closed > 0 {
            let mix = HadamardMix::new(self.head).expect("a mix");
            let mut turned = vec![0.0; self.head];
            mix.turn(query, &mut turned);
            let words = self.pages_of(&block.closed, closed, kv);
            let pages = ClosedPages::new(self.page(), &words, self.stride()).expect("pages");
            pages.scores(FIRST, query, &turned, &mut scores[..closed * PAGE]);
        }
        for (place, score) in scores.iter_mut().enumerate() {
            if let Some(line) = Self::open_line(closed, place, 0) {
                let keys = self.line(&block.open, line, kv);
                let parts = query.iter().enumerate();
                let along =
                    parts.map(|(at, &query)| f64::from(query) * f64::from(number(keys, at)));
                *score = along.sum::<f64>() as f32;
            }
        }
        scores.iter().map(|score| score * self.scale).collect()
    }

    /// The values of each place up to `token`, each by its share, added together: what a head
    /// of queries takes before the sum of its shares and its gates.
    pub fn taken(&self, block: &Block, token: usize, kv: usize, shares: &[f32]) -> Vec<f32> {
        let closed = token / PAGE;
        let mut value = vec![0.0; self.head];
        if closed > 0 {
            let mix = HadamardMix::new(self.head).expect("a mix");
            let words = self.pages_of(&block.closed, closed, self.kv_heads + kv);
            let pages = ClosedPages::new(self.page(), &words, self.stride()).expect("pages");
            let mut line = vec![0.0; self.head];
            pages.gather(FIRST, &shares[..closed * PAGE], &mix, &mut line, &mut value);
        }
        for (place, &share) in shares.iter().enumerate().take(token + 1) {
            if let Some(line) = Self::open_line(closed, place, 1) {
                let values = self.line(&block.open, line, kv);
                for (at, sum) in value.iter_mut().enumerate() {
                    *sum += share * number(values, at);
                }
            }
        }
        value
    }

    /// Hold the page of rank `page` of a piece to the page that filled, which it codes. `ties`
    /// counts the codes that are the neighbours of the processor's, on a cut.
    pub fn closed(&self, block: &Block, page: usize, ties: &mut usize) -> Result<(), String> {
        let own = self.page().words();
        for side in 0..2 {
            for kv in 0..self.kv_heads {
                let start = page * self.stride() + (side * self.kv_heads + kv) * own;
                let words = &block.closed[start..][..own];
                let lines = |token: usize| self.line(&block.open, side * PAGE + token, kv);
                let named = |why: String| format!("page {page}, side {side}, head {kv}: {why}");
                self.coded(words, lines, ties).map_err(named)?;
            }
        }
        Ok(())
    }

    /// One page of one head: its means, then the codes and the scale of each line.
    fn coded<'w>(
        &self,
        words: &[u32],
        lines: impl Fn(usize) -> &'w [u32],
        ties: &mut usize,
    ) -> Result<(), String> {
        let head = self.head;
        let mean: Vec<f32> = (0..head).map(|at| number(words, at)).collect();
        for (at, &mean) in mean.iter().enumerate() {
            let sum: f64 = (0..PAGE).map(|token| f64::from(number(lines(token), at))).sum();
            if !kept(mean, sum / PAGE as f64) {
                return Err(format!("mean {at} is {mean} for {}", sum / PAGE as f64));
            }
        }
        let (bits, codes) = (self.levels.bits() as usize, &words[(head + PAGE) / 2..]);
        let mix = HadamardMix::new(head).expect("a mix");
        for token in 0..PAGE {
            let line = lines(token);
            let apart = mean.iter().enumerate().map(|(at, mean)| number(line, at) - mean);
            let apart: Vec<f32> = apart.collect();
            let mut mixed = vec![0.0; head];
            mix.mix(&apart, &mut mixed);
            let square: f64 = mixed.iter().map(|&x| f64::from(x) * f64::from(x)).sum();
            let spread = ((square / head as f64 + FLOOR) as f32).sqrt();
            let [mut along, mut squared] = [0.0_f64; 2];
            for (at, &x) in mixed.iter().enumerate() {
                let place = (token * head + at) * bits;
                let code = codes[place / 32] >> (place % 32) & ((1 << bits) - 1);
                let wanted = self.levels.code(x, spread);
                if code != wanted {
                    if !self.on_a_cut(code ^ wanted, x.abs() / spread) {
                        return Err(format!("line {token}, code {at} is {code} for {wanted}"));
                    }
                    *ties += 1;
                }
                let level = f64::from(self.levels.value(code));
                along += level * f64::from(x);
                squared += level * level;
            }
            let scale = number(words, head + token);
            if !kept(scale, along / squared) {
                return Err(format!("line {token}, scale {scale} for {}", along / squared));
            }
        }
        Ok(())
    }

    /// Whether two codes that differ in the bits of `apart` may both be that of a number of this
    /// size: its size is then on a cut, or it is a zero whose sign differs.
    fn on_a_cut(&self, apart: u32, size: f32) -> bool {
        let sign = 1 << (self.levels.bits() - 1);
        let near = |cut: &f32| (size - cut).abs() <= NEAR;
        let rank = apart & (sign - 1) == 0 || self.levels.cuts().iter().any(near);
        rank && (apart & sign == 0 || size <= NEAR)
    }
}
