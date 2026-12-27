//! Four independent rows in the original packed layout. No ISA-specific code.
use super::{scale, Q1Matrix, Q1_BYTES, Q1_WEIGHTS};
use crate::Error;

const LANES: usize = 4;
const SIGN: u32 = 1 << 31;

impl Q1Matrix<'_> {
    /// Borrow a nonempty contiguous group of already validated rows.
    /// No scale is reread. The returned view borrows the same model file.
    pub fn stripe(&self, first: usize, rows: usize) -> Result<Self, Error> {
        if rows == 0 || first >= self.rows || rows > self.rows - first {
            return Err(Error::RowOutOfRange);
        }
        // Each endpoint is within the byte length verified at construction.
        let bytes = &self.bytes[first * self.stride..(first + rows) * self.stride];
        Ok(Self { rows, bytes, ..*self })
    }

    /// Single-thread projection. Same lengths, reduction order,
    /// refusal and partial-output contract as [Self::gemv_f32].
    ///
    /// Interleave four output rows to share the input loads. Every accumulator
    /// sees exactly one product per column. Tails use the scalar implementation.
    /// This path is opt-in. It needs no allocation or optional CPU features.
    pub fn gemv_f32_panel4(&self, input: &[f32], output: &mut [f32]) -> Result<(), Error> {
        if self.rows < LANES {
            return self.gemv_f32(input, output);
        }
        if input.len() != self.cols || output.len() != self.rows {
            return Err(Error::InvalidLength);
        }
        if !input.iter().all(|x| x.is_finite()) {
            return Err(Error::NonFiniteInput);
        }
        // rows >= LANES, so this product fits the validated payload.
        let mut panels = self.bytes.chunks_exact(LANES * self.stride);
        let mut groups = output.chunks_exact_mut(LANES);
        for (panel, dst) in panels.by_ref().zip(groups.by_ref()) {
            let (a, rest) = panel.split_at(self.stride);
            let (b, rest) = rest.split_at(self.stride);
            let (c, d) = rest.split_at(self.stride);
            let sums = four_dots([a, b, c, d], input)?;
            for (slot, sum) in dst.iter_mut().zip(sums) {
                let value = sum as f32;
                if !value.is_finite() {
                    return Err(Error::NonFiniteOutput);
                }
                *slot = value;
            }
        }
        let tail = groups.into_remainder();
        if !tail.is_empty() {
            let matrix = Q1Matrix { bytes: panels.remainder(), rows: tail.len(), ..*self };
            matrix.gemv_f32(input, tail)?;
        }
        Ok(())
    }
}

fn four_dots(rows: [&[u8]; LANES], input: &[f32]) -> Result<[f64; LANES], Error> {
    let mut sums = [0.0; LANES];
    let mut blocks = rows.map(|row| row.chunks_exact(Q1_BYTES));
    for xs in input.chunks_exact(Q1_WEIGHTS) {
        let mut gains = [0; LANES];
        let mut signs = [&[][..]; LANES];
        for i in 0..LANES {
            let block = blocks[i].next().ok_or(Error::InvalidLength)?;
            // A clear sign bit encodes -d. A set bit flips its sign to +d,
            // including when the original gain is negative or signed zero.
            gains[i] = (-scale(block)?).to_bits();
            signs[i] = &block[2..];
        }
        for (byte, chunk) in xs.chunks_exact(8).enumerate() {
            let packed = signs.map(|row| u32::from(row[byte]));
            for (bit, &x) in chunk.iter().enumerate() {
                for lane in 0..LANES {
                    let mask = (packed[lane] << (31 - bit)) & SIGN;
                    let weight = f32::from_bits(gains[lane] ^ mask);
                    sums[lane] += f64::from(weight * x);
                }
            }
        }
    }
    Ok(sums)
}
