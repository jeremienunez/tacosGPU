//! What the tests of the PTQ1_0 format write by themselves: the places of the digits, the
//! byte of five digits, a block, a draw from a fixed seed and the named bounds of
//! fixtures/hybrid/tolerances.tsv. Nothing here comes from the engine.
#![allow(dead_code)]

pub const WEIGHTS: usize = 128;
pub const BYTES: usize = 28;
/// The bytes of a block that hold digits; the last two hold the scale.
pub const PLACES: usize = 26;
/// How many values five base-3 digits take, and how many a byte takes.
pub const VALUES: usize = 243;
/// The byte of five digits 1: five null weights.
pub const NULL: u8 = 128;
const TOLERANCES: &str = include_str!("../../../../fixtures/hybrid/tolerances.tsv");

/// The column of digit `n` of the byte at `place`: sixteen columns between two digits of
/// one of the first 16 bytes, eight for the next 8, two for the last 2, which hold four.
pub fn column(place: usize, n: usize) -> Option<usize> {
    match place {
        0..=15 => Some(16 * n + place),
        16..=23 => Some(80 + 8 * n + (place - 16)),
        _ if n < 4 => Some(120 + 2 * n + (place - 24)),
        _ => None,
    }
}

/// The five digits of a value below 243, most significant first.
pub fn digits(value: usize) -> [i8; 5] {
    [81, 27, 9, 3, 1].map(|power| (value / power % 3) as i8)
}

/// The byte that the format writes for a value below 243: ceil(value * 256 / 243).
pub fn written(value: usize) -> u8 {
    (value * 256).div_ceil(VALUES) as u8
}

/// The digit that the format reads at rank `n` of any byte, written or not.
pub fn read(byte: u8, n: u32) -> i8 {
    ((usize::from(byte) * 3_usize.pow(n) % 256) * 3 / 256) as i8
}

/// The 28 bytes of 128 weights among -1, 0 and +1 and of the 16 bits of a scale.
pub fn encode(trits: &[i8], scale: u16) -> Vec<u8> {
    assert_eq!(trits.len(), WEIGHTS);
    let mut out = Vec::with_capacity(BYTES);
    for place in 0..PLACES {
        let digit = |n| column(place, n).map_or(0, |at| (trits[at] + 1) as usize);
        out.push(written((0..5).fold(0, |value, n| value * 3 + digit(n))));
    }
    out.extend_from_slice(&scale.to_le_bytes());
    out
}

/// A finite binary16 value from its definition: sign, exponent and fraction.
pub fn half(bits: u16) -> f32 {
    let (exponent, fraction) = (i32::from((bits >> 10) & 31), f64::from(bits & 1023));
    assert_ne!(exponent, 31, "{bits:#06x} is not finite");
    let magnitude = match exponent {
        0 => fraction / 1024.0 * 2.0_f64.powi(-14),
        _ => (1.0 + fraction / 1024.0) * 2.0_f64.powi(exponent - 15),
    };
    (if bits & 0x8000 != 0 { -magnitude } else { magnitude }) as f32
}

/// Numbers drawn from a fixed seed.
pub struct Draw(pub u64);

impl Draw {
    pub fn next(&mut self) -> u32 {
        self.0 =
            self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as u32
    }

    pub fn below(&mut self, count: u32) -> u32 {
        self.next() % count
    }

    pub fn trits(&mut self) -> Vec<i8> {
        (0..WEIGHTS).map(|_| self.below(3) as i8 - 1).collect()
    }

    /// A table of `rows` rows of `blocks` blocks; `scale` gives the 16 bits of each block.
    pub fn table(&mut self, rows: usize, blocks: usize, scale: impl Fn(&mut Self) -> u16) -> Table {
        let mut table = Table { bytes: Vec::new(), weights: Vec::new() };
        for _ in 0..rows * blocks {
            let (trits, bits) = (self.trits(), scale(self));
            table.bytes.extend(encode(&trits, bits));
            table.weights.extend(trits.iter().map(|&trit| f32::from(trit) * half(bits)));
        }
        table
    }
}

/// The bytes of a table and its weights, row after row.
pub struct Table {
    pub bytes: Vec<u8>,
    pub weights: Vec<f32>,
}

/// A bound of fixtures/hybrid/tolerances.tsv, with the way it is held.
pub fn bound(name: &str, operator: &str) -> f64 {
    let fields = TOLERANCES.lines().map(|line| line.split('\t').collect::<Vec<_>>());
    let line = fields.filter(|fields| fields[0] == name).collect::<Vec<_>>();
    assert_eq!(line.len(), 1, "{name}: one line of tolerances.tsv");
    assert_eq!(line[0][1], operator, "{name}: not held as {operator}");
    line[0][2].parse().unwrap()
}
