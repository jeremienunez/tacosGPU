//! Four independent rows in the original packed layout. WASM SIMD128 or portable.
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
            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            accumulate(&mut sums, gains, packed, chunk);
            #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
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

// One row per lane. Two pairs of F64 sums keep the scalar column order.
// No relaxed SIMD, horizontal reduction or unaligned pointer access.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[inline(always)]
fn accumulate(sums: &mut [f64; LANES], gains: [u32; LANES], packed: [u32; LANES], chunk: &[f32]) {
    use core::arch::wasm32::*;
    let base = u32x4(gains[0], gains[1], gains[2], gains[3]);
    let bits = u32x4(packed[0], packed[1], packed[2], packed[3]);
    let mut lo = f64x2(sums[0], sums[1]);
    let mut hi = f64x2(sums[2], sums[3]);
    for (bit, &x) in chunk.iter().enumerate() {
        let mask = v128_and(u32x4_shl(bits, 31 - bit as u32), u32x4_splat(SIGN));
        let product = f32x4_mul(v128_xor(base, mask), f32x4_splat(x));
        let upper = i32x4_shuffle::<2, 3, 2, 3>(product, product);
        lo = f64x2_add(lo, f64x2_promote_low_f32x4(product));
        hi = f64x2_add(hi, f64x2_promote_low_f32x4(upper));
    }
    *sums = [
        f64x2_extract_lane::<0>(lo),
        f64x2_extract_lane::<1>(lo),
        f64x2_extract_lane::<0>(hi),
        f64x2_extract_lane::<1>(hi),
    ];
}
