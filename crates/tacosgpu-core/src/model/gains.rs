//! `Gains`: the gains of a normalization, read where the file stores them.
use crate::Error;

/// How many bytes one gain takes in the file.
const GAIN_BYTES: usize = 4;

/// The gains of one normalization, borrowed from the file.
///
/// The file stores them as 32-bit floats, low byte first, at a place that
/// need not suit a float in memory: they are read four bytes at a time and
/// written into a row of the caller, which the normalization then reads.
/// Each one was found finite when the weights were read.
#[derive(Debug, Clone, Copy)]
pub struct Gains<'a> {
    bytes: &'a [u8],
}

impl<'a> Gains<'a> {
    /// The payload of a tensor of 32-bit floats, as gains.
    pub(super) const fn over(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    /// Whether no gain is infinite or not a number.
    pub(super) fn all_finite(&self) -> bool {
        self.values().all(f32::is_finite)
    }

    /// How many gains: the length of the row that takes them.
    pub const fn len(&self) -> usize {
        self.bytes.len() / GAIN_BYTES
    }

    /// Never true for the gains of a model: a tensor holds at least one value.
    pub const fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Write every gain into `row`, in the order of the file.
    ///
    /// A row of another length is refused (`InvalidLength`) and left as it
    /// was.
    pub fn write(&self, row: &mut [f32]) -> Result<(), Error> {
        if row.len() != self.len() {
            return Err(Error::InvalidLength);
        }
        for (slot, gain) in row.iter_mut().zip(self.values()) {
            *slot = gain;
        }
        Ok(())
    }

    fn values(&self) -> impl Iterator<Item = f32> + 'a {
        self.bytes.chunks_exact(GAIN_BYTES).map(|stored| {
            let mut word = [0; GAIN_BYTES];
            word.copy_from_slice(stored);
            f32::from_le_bytes(word)
        })
    }
}
