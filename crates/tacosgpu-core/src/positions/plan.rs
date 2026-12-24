//! What a model fixes about its rotary positions.
use super::extension::{magnitude, speed_change};
use crate::elementary::{exp_wide, ln_wide};
use crate::Error;

/// How a model extends its positions past its trained context.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RotaryScaling {
    /// No extension: every pair turns at its own speed.
    None,
    /// YaRN: the slow pairs turn `factor` times slower, and the values are
    /// multiplied by a magnitude that grows with the factor.
    /// `original_context` is the context that the model was trained with.
    Yarn { factor: f32, original_context: u32 },
}

/// The plan of the rotary positions of one model. Build it once, then ask it
/// for the table of each position.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RotaryPositions {
    pub(super) head: usize,
    /// The angle of a pair is the angle of the pair before, times this.
    pub(super) theta_scale: f32,
    /// The speed of the slow pairs: 1 without extension.
    pub(super) freq_scale: f32,
    /// With an extension, the two pairs between which the speed changes.
    pub(super) ramp: Option<(f32, f32)>,
    /// What cosines and sines are multiplied by: 1 without extension.
    pub(super) magnitude: f32,
}

impl RotaryPositions {
    /// `head` is how many values a head holds and `freq_base` the frequency
    /// base of the model; both come from its file.
    ///
    /// Refused, in this order: a head of zero or of an odd number of values
    /// (`InvalidShape`), a base that is not a number over 1
    /// (`InvalidFrequency`), a factor that is not a number of 1 or more, or
    /// one of the three largest floats (`InvalidScale`), a trained context of
    /// zero (`InvalidShape`).
    pub fn new(head: usize, freq_base: f32, scaling: RotaryScaling) -> Result<Self, Error> {
        if head == 0 || head % 2 != 0 {
            return Err(Error::InvalidShape);
        }
        if !(freq_base.is_finite() && freq_base > 1.0) {
            return Err(Error::InvalidFrequency);
        }
        if let RotaryScaling::Yarn { factor, original_context } = scaling {
            // The speed is 1 / factor and the magnitude needs 1 / speed: for
            // the three largest floats that is infinite, and for infinity too.
            if !(factor >= 1.0 && (1.0 / (1.0 / factor)).is_finite()) {
                return Err(Error::InvalidScale);
            }
            if original_context == 0 {
                return Err(Error::InvalidShape);
            }
        }
        // The base to the power -2 / head. The exponent is a 32-bit float, the
        // power is computed in 64 bits and rounded once.
        let exponent = -2.0 / head as f32;
        let theta_scale = exp_wide(f64::from(exponent) * ln_wide(f64::from(freq_base))) as f32;
        Ok(match scaling {
            RotaryScaling::None => {
                Self { head, theta_scale, freq_scale: 1.0, ramp: None, magnitude: 1.0 }
            }
            RotaryScaling::Yarn { factor, original_context } => {
                let freq_scale = 1.0 / factor;
                Self {
                    head,
                    theta_scale,
                    freq_scale,
                    ramp: Some(speed_change(head, original_context, freq_base)),
                    magnitude: magnitude(freq_scale),
                }
            }
        })
    }

    /// How many values a head holds: the length of a table.
    pub const fn head(&self) -> usize {
        self.head
    }
}
