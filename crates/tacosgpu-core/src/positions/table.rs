//! The cosine and the sine of each pair at one position.
use super::plan::RotaryPositions;
use crate::elementary::sin_cos_f32;
use crate::Error;

/// The speed changes over at least this many pairs.
const THOUSANDTH: f32 = 0.001;

impl RotaryPositions {
    /// The angle of one pair. `full` is its angle at full speed: the position
    /// times the step, once per pair before it.
    fn angle(&self, pair: usize, full: f32) -> f32 {
        let slower = self.freq_scale * full;
        let Some((low, high)) = self.ramp else {
            return slower;
        };
        // The share of the full speed: 1 up to `low`, 0 from `high` on.
        let width = high - low;
        let y = (pair as f32 - low) / if THOUSANDTH > width { THOUSANDTH } else { width };
        let y = if 0.0 > y { 0.0 } else { y };
        let mix = 1.0 - if 1.0 < y { 1.0 } else { y };
        slower * (1.0 - mix) + full * mix
    }

    /// Write the table of one position: for each pair of a head, the cosine
    /// of its angle then its sine, both times the magnitude. The same table
    /// serves every head and every block.
    ///
    /// The position is rounded to a 32-bit float first. A table whose length
    /// is not `head()` is refused with `InvalidLength`, untouched.
    pub fn write_table(&self, position: u32, table: &mut [f32]) -> Result<(), Error> {
        if table.len() != self.head {
            return Err(Error::InvalidLength);
        }
        let mut full = position as f32;
        for (pair, entry) in table.chunks_exact_mut(2).enumerate() {
            let (sine, cosine) = sin_cos_f32(self.angle(pair, full));
            entry[0] = cosine * self.magnitude;
            entry[1] = sine * self.magnitude;
            full *= self.theta_scale;
        }
        Ok(())
    }
}
