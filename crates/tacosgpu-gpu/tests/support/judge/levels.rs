//! The levels that a card rounded a row to, held to the values that the processor rounds.
//!
//! A value that falls almost half way between two steps may leave on either side on a path of 32
//! bits, and neither is wrong: docs/HYBRID.md says why. The bound `near_tie` says how near.
//! There, and nowhere else, the processor takes the level of the card, so that what follows is
//! still held to it.

/// The values that share one scale, and those of a packed block.
const GROUP: usize = 32;
const BLOCK: usize = 128;
/// The words of a row of a packed block, one for each group: seven planes of magnitudes, lowest
/// first, then the signs, then the scales.
const UNITS: usize = BLOCK / GROUP;
const MAGNITUDES: usize = 7;
const STEPS: f64 = 127.0;
/// How far two scales may be: one is a division of 32 bits, of a value that is near already.
const SCALES: f64 = 1e-5;

/// A packed row, whose blocks take `rows` rows of words each: a family may keep more there.
pub struct Packed<'w> {
    pub words: &'w [u32],
    pub rows: usize,
}

/// The values that left on the other side of a tie.
#[derive(Debug, Clone, Copy, Default)]
pub struct Beside {
    /// How many.
    pub count: usize,
    /// How far from the tie the farthest one was, in steps.
    pub farthest: f64,
}

impl Packed<'_> {
    fn word(&self, group: usize, row: usize) -> u32 {
        self.words[(group / UNITS * self.rows + row) * UNITS + group % UNITS]
    }

    /// The level of value `at`, without its sign.
    fn level(&self, at: usize) -> u32 {
        let bit = |plane| self.word(at / GROUP, plane) >> (at % GROUP) & 1;
        (0..MAGNITUDES).map(|plane| bit(plane) << plane).sum()
    }

    fn negative(&self, at: usize) -> bool {
        self.word(at / GROUP, MAGNITUDES) >> (at % GROUP) & 1 == 1
    }

    /// Round `row` as the card did. Gives the first value that no tie explains, if there is one.
    pub fn round(&self, row: &mut [f32], near_tie: f64, beside: &mut Beside) -> Result<(), String> {
        for (group, values) in row.chunks_mut(GROUP).enumerate() {
            let high = values.iter().fold(0.0_f64, |all, value| all.max(f64::from(value.abs())));
            let (scale, given) = (high / STEPS, self.word(group, MAGNITUDES + 1));
            let given = f64::from(f32::from_bits(given));
            if (given - scale).abs() > SCALES * scale {
                return Err(format!("the scale of group {group}: {given:e} for {scale:e}"));
            }
            for (place, value) in values.iter_mut().enumerate() {
                let at = group * GROUP + place;
                let steps = f64::from(value.abs()) * STEPS / high.max(f64::MIN_POSITIVE);
                let (own, found) = (steps.round_ties_even(), f64::from(self.level(at)));
                if found != own {
                    // The tie is half way between the two levels, if they are neighbours.
                    let apart = (steps - (found + own) / 2.0).abs();
                    if (found - own).abs() > 1.0 || apart > near_tie {
                        return Err(format!("value {at}: level {found} for {steps:.6} steps"));
                    }
                    beside.count += 1;
                    beside.farthest = beside.farthest.max(apart);
                }
                if found > 0.0 && self.negative(at) != (*value < 0.0) {
                    return Err(format!("value {at}: the sign of {value}"));
                }
                *value = (found * scale).copysign(f64::from(*value)) as f32;
            }
        }
        Ok(())
    }
}
