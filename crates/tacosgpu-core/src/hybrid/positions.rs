//! The table of the position of a text token, for a head of which only the
//! first values turn, cut in sections.
use crate::{Error, RotaryPositions, RotaryScaling};

/// The positions that move with a text: the first three of a token. The
/// fourth stays at 0.
const MOVED: usize = 3;

/// The plan of the positions of a hybrid model, for text alone.
///
/// A token has four positions. A text gives the first three the place of the
/// token and leaves the fourth at 0. The pairs of a head are dealt to the
/// first three positions in turn, each for as many pairs as its section
/// says; the pairs that are left go to the fourth and do not turn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextPositions {
    plan: RotaryPositions,
    freq_base: f32,
    sections: [usize; 4],
}

impl TextPositions {
    /// Refused: no value to turn or an odd count of them (`InvalidShape`),
    /// and a base that is not over 1 (`InvalidFrequency`).
    pub(super) fn new(rotary: usize, freq_base: f32, sections: [usize; 4]) -> Result<Self, Error> {
        let plan = RotaryPositions::new(rotary, freq_base, RotaryScaling::None)?;
        Ok(Self { plan, freq_base, sections })
    }

    /// How many values of a head turn: its first ones.
    pub const fn rotary(&self) -> usize {
        self.plan.head()
    }

    /// The frequency base of the positions.
    pub const fn freq_base(&self) -> f32 {
        self.freq_base
    }

    /// How many pairs each of the four positions of a token takes.
    pub const fn sections(&self) -> [usize; 4] {
        self.sections
    }

    /// Whether pair `pair` of a head turns with the place of a text token.
    pub fn turns(&self, pair: usize) -> bool {
        // The sections cover the pairs: the configuration checked it.
        let part = pair % (self.rotary() / 2);
        self.sections.get(part % MOVED).is_some_and(|&section| part / MOVED < section)
    }

    /// Write the table of one position: for each pair, its cosine then its
    /// sine. A pair that does not turn is written 1, 0.
    ///
    /// `table` must be `rotary` values long (`InvalidLength`).
    pub fn write_table(&self, position: u32, table: &mut [f32]) -> Result<(), Error> {
        self.plan.write_table(position, table)?;
        for (pair, entry) in table.chunks_exact_mut(2).enumerate() {
            if !self.turns(pair) {
                entry.copy_from_slice(&[1.0, 0.0]);
            }
        }
        Ok(())
    }
}
