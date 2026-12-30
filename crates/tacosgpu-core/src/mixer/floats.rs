//! A tensor of 32-bit floats, left in place in the model file.
use crate::operators::all_finite;
use crate::Error;

/// The bytes of one value: a 32-bit float, low byte first.
const WIDTH: usize = 4;

/// A tensor of 32-bit floats, left in place in the model file.
///
/// The file stores each value low byte first, at a place that need not suit a
/// float in memory: a value is read four bytes at a time, when it is used, and
/// nothing is copied. Every value was found finite when the view was made.
#[derive(Debug, Clone, Copy)]
pub struct Floats<'a> {
    bytes: &'a [u8],
}

impl<'a> Floats<'a> {
    /// Check every value once: `InvalidLength` for bytes that are not whole
    /// values, `InvalidScale` for an infinite or NaN value.
    pub fn new(bytes: &'a [u8]) -> Result<Self, Error> {
        if bytes.len() % WIDTH != 0 {
            return Err(Error::InvalidLength);
        }
        let floats = Self { bytes };
        if !floats.iter().all(f32::is_finite) {
            return Err(Error::InvalidScale);
        }
        Ok(floats)
    }

    /// The same view over bytes whose values were all found finite once already.
    pub(crate) fn over_found_finite(bytes: &'a [u8]) -> Option<Self> {
        (bytes.len() % WIDTH == 0).then_some(Self { bytes })
    }

    /// How many values.
    pub const fn len(&self) -> usize {
        self.bytes.len() / WIDTH
    }

    pub const fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// The values, in the order of the file.
    pub fn iter(&self) -> impl Iterator<Item = f32> + 'a {
        self.bytes.chunks_exact(WIDTH).map(|stored| {
            let mut word = [0; WIDTH];
            word.copy_from_slice(stored);
            f32::from_le_bytes(word)
        })
    }

    /// The tensor as consecutive rows of `row` values, which is not zero.
    pub(super) fn rows(&self, row: usize) -> impl Iterator<Item = Floats<'a>> {
        self.bytes.chunks_exact(WIDTH * row).map(|bytes| Floats { bytes })
    }

    /// Write every value into `row`, in the order of the file. A row of
    /// another length is refused (`InvalidLength`) and left as it was.
    pub fn write(&self, row: &mut [f32]) -> Result<(), Error> {
        if row.len() != self.len() {
            return Err(Error::InvalidLength);
        }
        for (slot, value) in row.iter_mut().zip(self.iter()) {
            *slot = value;
        }
        Ok(())
    }

    /// The product of the tensor, as a table of rows of `input.len()` values,
    /// by a row: one value per row of the table.
    ///
    /// Each weight is multiplied by its value in 32 bits; the products are
    /// added in the order of the columns in a 64-bit sum, which is rounded
    /// once to 32 bits, as the product of a ternary table does.
    ///
    /// Bad lengths (`InvalidLength`) and an infinite or NaN value
    /// (`NonFiniteInput`) are refused before anything is written. On
    /// `NonFiniteOutput` a sum has left the 32-bit range and the output may
    /// be partly written: discard it.
    pub fn gemv_f32(&self, input: &[f32], output: &mut [f32]) -> Result<(), Error> {
        if input.is_empty() || input.len().checked_mul(output.len()) != Some(self.len()) {
            return Err(Error::InvalidLength);
        }
        if !all_finite(input) {
            return Err(Error::NonFiniteInput);
        }
        for (weights, slot) in self.rows(input.len()).zip(output.iter_mut()) {
            let mut sum = 0.0_f64;
            for (weight, &value) in weights.iter().zip(input) {
                sum += f64::from(weight * value);
            }
            let sum = sum as f32;
            if !sum.is_finite() {
                return Err(Error::NonFiniteOutput);
            }
            *slot = sum;
        }
        Ok(())
    }
}
