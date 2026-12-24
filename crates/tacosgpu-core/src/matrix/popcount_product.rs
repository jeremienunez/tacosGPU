//! The portable bit-plane product.
use super::activation_block::ActivationBlock;
use super::format::{div_ceil, Format, GROUP_SIZE};
use super::packed_matrix::PackedMatrix;
use crate::Error;

impl PackedMatrix<'_> {
    fn weight_planes(&self, row: &[u8], g: usize) -> (u32, u32) {
        let first = g * GROUP_SIZE;
        let width = (self.cols - first).min(GROUP_SIZE);
        if self.format == Format::Binary {
            let start = first / 8;
            let count = div_ceil(width, 8);
            let mut word = [0; 4];
            word[..count].copy_from_slice(&row[start..start + count]);
            return (u32::from_le_bytes(word), 0);
        }
        let mut pos = 0;
        let mut neg = 0;
        for i in 0..width {
            match self.format.decode(row, first + i) {
                1 => pos |= 1_u32 << i,
                -1 => neg |= 1_u32 << i,
                _ => {}
            }
        }
        (pos, neg)
    }

    /// Portable bit-plane candidate. Same integer arithmetic/scaling as reference.
    /// This is not yet a NEON specialization, nor a proven speed improvement.
    /// Caller supplies exactly activation_blocks() reusable workspace entries.
    pub fn gemv_i8_popcount(
        &self,
        input: &[i8],
        activation_scales: &[f32],
        workspace: &mut [ActivationBlock],
        output: &mut [f32],
    ) -> Result<(), Error> {
        self.validate_i8(input, activation_scales, output)?;
        if workspace.len() != self.groups {
            return Err(Error::InvalidLength);
        }
        for (block, values) in workspace.iter_mut().zip(input.chunks(GROUP_SIZE)) {
            *block = ActivationBlock::from_values(values);
        }
        for (r, out) in output.iter_mut().enumerate() {
            let row = self.row(r);
            let mut total = 0.0_f32;
            for (g, block) in workspace.iter().enumerate() {
                let (pos, neg) = self.weight_planes(row, g);
                let dot = match self.format {
                    Format::Binary => block.dot_binary(pos),
                    Format::Ternary => block.dot_planes(pos, neg),
                };
                total += (dot as f32 * self.scales[r * self.groups + g]) * activation_scales[g];
            }
            if !total.is_finite() {
                return Err(Error::NonFiniteOutput);
            }
            *out = total;
        }
        Ok(())
    }
}
