//! The sizes that a code of 4 or of 2 bits can name.

/// The levels of Lloyd and Max for numbers of unit spread that follow a normal law: those that
/// lose the least. scripts/kv_levels.py computes them, and fixtures/kv/levels.tsv keeps them.
///
/// The high bit of a code is the sign of a number, the others the rank of its size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KvLevels {
    /// One less than the sizes: a cut is midway between two of them.
    cuts: &'static [f32],
    sizes: &'static [f32],
}

impl KvLevels {
    pub const FOUR_BITS: Self = Self {
        cuts: &[
            0.258_653_34,
            0.523_172_6,
            0.800_562_6,
            1.100_455_3,
            1.438_373_7,
            1.844_763_4,
            2.401_953_7,
        ],
        sizes: &[
            0.128_630_22,
            0.388_676_46,
            0.657_668_77,
            0.943_456_53,
            1.257_453_9,
            1.619_293_5,
            2.070_233_3,
            2.733_674,
        ],
    };
    pub const TWO_BITS: Self = Self { cuts: &[0.981_658_76], sizes: &[0.452_819_17, 1.510_498_4] };

    /// How many bits a code has.
    pub const fn bits(&self) -> u32 {
        self.sizes.len().ilog2() + 1
    }

    pub const fn cuts(&self) -> &'static [f32] {
        self.cuts
    }

    pub const fn sizes(&self) -> &'static [f32] {
        self.sizes
    }

    /// The code of `number`, in a row whose spread is `spread`. A size on a cut takes the level
    /// under it, and a zero is positive whatever its sign.
    pub fn code(&self, number: f32, spread: f32) -> u32 {
        let (sign, size) = if number < 0.0 { (self.sizes.len(), -number) } else { (0, number) };
        let rank = self.cuts.iter().filter(|&&cut| cut < size / spread).count();
        (sign + rank) as u32
    }

    /// The size that a code names, with its sign, for a row of unit spread. Bits above those of
    /// a code are not read.
    pub fn value(&self, code: u32) -> f32 {
        let count = self.sizes.len();
        let size = self.sizes[code as usize % count];
        if code as usize & count == 0 {
            size
        } else {
            -size
        }
    }
}
