use crate::Error;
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
    fn per_byte(self) -> usize {
        match self {
            Self::Binary => 8,
            Self::Ternary => 4,
        }
    }

    fn bits(self) -> usize {
        8 / self.per_byte()
    }

    fn decode(self, row: &[u8], col: usize) -> i32 {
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

fn div_ceil(n: usize, denominator: usize) -> usize {
    n / denominator + if n % denominator != 0 { 1 } else { 0 }
}

/// Borrowed packed weights, no copy. Each row begins on a byte boundary.
/// Scale layout: row-major f32, one nonnegative finite scale per 32 weights,
/// including a partial final group. Unused high bits of a row's last byte are zero.
#[derive(Debug, Clone, Copy)]
pub struct PackedMatrix<'a> {
    format: Format,
    rows: usize,
    cols: usize,
    row_bytes: usize,
    groups: usize,
    bytes: &'a [u8],
    scales: &'a [f32],
}

/// Reusable activation workspace, one block per 32 int8 activations.
/// Planes represent signed two's-complement values, including -128 exactly.
#[derive(Debug, Clone, Copy, Default)]
pub struct ActivationBlock {
    planes: [u32; 8],
    sum: i32,
}

impl ActivationBlock {
    fn from_values(values: &[i8]) -> Self {
        let mut block = Self::default();
        for (index, &value) in values.iter().enumerate() {
            block.sum += i32::from(value);
            let raw = value as u8;
            for (p, plane) in block.planes.iter_mut().enumerate() {
                *plane |= u32::from((raw >> p) & 1) << index;
            }
        }
        block
    }

    fn dot_planes(&self, positive: u32, negative: u32) -> i32 {
        let mut sum = 0;
        for (p, &plane) in self.planes.iter().enumerate() {
            let count = (positive & plane).count_ones() as i32
                - (negative & plane).count_ones() as i32;
            let coefficient = if p == 7 { -128 } else { 1 << p };
            sum += count * coefficient;
        }
        sum
    }

    fn dot_binary(&self, positive: u32) -> i32 {
        2 * self.dot_planes(positive, 0) - self.sum
    }
}

fn scales_valid(scales: &[f32]) -> bool {
    scales.iter().all(|v| v.is_finite() && *v >= 0.0)
}

impl<'a> PackedMatrix<'a> {
    pub fn new(
        format: Format,
        rows: usize,
        cols: usize,
        bytes: &'a [u8],
        scales: &'a [f32],
    ) -> Result<Self, Error> {
        if rows == 0 || cols == 0 {
            return Err(Error::InvalidShape);
        }
        let row_bytes = div_ceil(cols, format.per_byte());
        let groups = div_ceil(cols, GROUP_SIZE);
        let expected_bytes = rows.checked_mul(row_bytes).ok_or(Error::SizeOverflow)?;
        let expected_scales = rows.checked_mul(groups).ok_or(Error::SizeOverflow)?;
        if bytes.len() != expected_bytes || scales.len() != expected_scales {
            return Err(Error::InvalidLength);
        }
        if !scales_valid(scales) {
            return Err(Error::InvalidScale);
        }
        for row in bytes.chunks_exact(row_bytes) {
            let tail = cols % format.per_byte();
            if tail != 0 && row[row_bytes - 1] >> (tail * format.bits()) != 0 {
                return Err(Error::InvalidPadding);
            }
            if format == Format::Ternary {
                // Both bits set at the same position indicates a reserved code.
                if row.iter().any(|&b| (b & (b >> 1) & 0x55) != 0) {
                    return Err(Error::InvalidCode);
                }
            }
        }
        Ok(Self { format, rows, cols, row_bytes, groups, bytes, scales })
    }

    pub const fn rows(&self) -> usize { self.rows }
    pub const fn cols(&self) -> usize { self.cols }
    pub const fn activation_blocks(&self) -> usize { self.groups }

    fn check_lengths(&self, input: usize, output: usize) -> Result<(), Error> {
        if input != self.cols || output != self.rows {
            return Err(Error::InvalidLength);
        }
        Ok(())
    }

    fn row(&self, index: usize) -> &[u8] {
        let start = index * self.row_bytes;
        &self.bytes[start..start + self.row_bytes]
    }

    /// F32 scalar reference. No per-call heap allocation.
    /// On NonFiniteOutput the output may have been partially written; discard it.
    pub fn gemv_f32(&self, input: &[f32], output: &mut [f32]) -> Result<(), Error> {
        self.check_lengths(input.len(), output.len())?;
        if !input.iter().all(|x| x.is_finite()) {
            return Err(Error::NonFiniteInput);
        }
        for (r, out) in output.iter_mut().enumerate() {
            let row = self.row(r);
            let mut total = 0.0_f32;
            for (g, values) in input.chunks(GROUP_SIZE).enumerate() {
                let mut sum = 0.0_f32;
                for (i, &v) in values.iter().enumerate() {
                    sum += self.format.decode(row, g * GROUP_SIZE + i) as f32 * v;
                }
                total += sum * self.scales[r * self.groups + g];
            }
            if !total.is_finite() { return Err(Error::NonFiniteOutput); }
            *out = total;
        }
        Ok(())
    }

    fn validate_i8(
        &self, input: &[i8], activation_scales: &[f32], output: &[f32],
    ) -> Result<(), Error> {
        self.check_lengths(input.len(), output.len())?;
        if activation_scales.len() != self.groups { return Err(Error::InvalidLength); }
        if !scales_valid(activation_scales) { return Err(Error::InvalidScale); }
        Ok(())
    }

    /// Exact integer dot oracle, one combined scale per block.
    pub fn gemv_i8_reference(
        &self,
        input: &[i8],
        activation_scales: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        self.validate_i8(input, activation_scales, output)?;
        for (r, out) in output.iter_mut().enumerate() {
            let row = self.row(r);
            let mut total = 0.0_f32;
            for (g, values) in input.chunks(GROUP_SIZE).enumerate() {
                let dot: i32 = values.iter().enumerate().map(|(i, &v)| {
                    self.format.decode(row, g * GROUP_SIZE + i) * i32::from(v)
                }).sum();
                total += (dot as f32 * self.scales[r * self.groups + g]) * activation_scales[g];
            }
            if !total.is_finite() { return Err(Error::NonFiniteOutput); }
            *out = total;
        }
        Ok(())
    }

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
        if workspace.len() != self.groups { return Err(Error::InvalidLength); }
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
            if !total.is_finite() { return Err(Error::NonFiniteOutput); }
            *out = total;
        }
        Ok(())
    }
}
