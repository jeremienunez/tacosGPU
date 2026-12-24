//! The two formats, how one weight is read, the size of a group.
pub const GROUP_SIZE: usize = 32;

/// Internal row-major experimental formats. Not wire-compatible with GGUF.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// LSB first: 0 = -1, 1 = +1.
    Binary,
    /// Two bits per weight: 00 = 0, 01 = +1, 10 = -1, 11 = invalid.
    Ternary,
}

impl Format {
    pub(super) fn per_byte(self) -> usize {
        match self {
            Self::Binary => 8,
            Self::Ternary => 4,
        }
    }

    pub(super) fn bits(self) -> usize {
        8 / self.per_byte()
    }

    pub(super) fn decode(self, row: &[u8], col: usize) -> i32 {
        let n = self.per_byte();
        let code = (row[col / n] >> ((col % n) * self.bits())) & ((1 << self.bits()) - 1);
        match self {
            Self::Binary => 2 * i32::from(code) - 1,
            Self::Ternary => match code {
                1 => 1,
                2 => -1,
                _ => 0, // invalid 3 was rejected in new()
            },
        }
    }
}

pub(super) fn div_ceil(n: usize, denominator: usize) -> usize {
    n / denominator + if n % denominator != 0 { 1 } else { 0 }
}
