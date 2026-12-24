//! The projection methods that the study compares. Shapes and payloads are validated by the caller.

// Same finite binary16 semantics as the core. The core validates before timing.
#[inline(always)]
fn scale(b: &[u8]) -> f32 {
    let v = u16::from_le_bytes([b[0], b[1]]) as u32;
    let sign = (v & 32768) << 16;
    let e = (v >> 10) & 31;
    let m = v & 1023;
    let bits = if e == 0 {
        (m as f32 * (1.0 / 16777216.0)).to_bits()
    } else {
        ((e + 112) << 23) | (m << 13)
    };
    f32::from_bits(sign | bits)
}

// A sign flip costs no floating multiply. Eight independent reductions break
// the scalar dependency chain. Apply the shared scale once per 128 inputs.
pub(super) fn lanes(w: &[u8], x: &[f32], y: &mut [f32]) {
    let stride = x.len() / 128 * 18;
    for (row, dst) in w.chunks_exact(stride).zip(y) {
        let mut sum = 0.0;
        for (block, a) in row.chunks_exact(18).zip(x.chunks_exact(128)) {
            let mut s = [0.0; 8];
            for (&byte, chunk) in block[2..].iter().zip(a.chunks_exact(8)) {
                for i in 0..8 {
                    let sign = (((!byte >> i) & 1) as u32) << 31;
                    s[i] += f32::from_bits(chunk[i].to_bits() ^ sign);
                }
            }
            sum += scale(block) * ((s[0]+s[1]+s[2]+s[3]) + (s[4]+s[5]+s[6]+s[7]));
        }
        *dst = sum;
    }
}

// One subset-sum table for each independent g-tuple of activations.
// N = 16 (g=4) or 256 (g=8). Low bit selects the first activation.
fn build<const N: usize>(a: &[f32], table: &mut [f32; N]) {
    table[0] = 0.0;
    for (bit, &x) in a.iter().enumerate() {
        let (lo, hi) = table.split_at_mut(1 << bit);
        for (neg, pos) in lo.iter_mut().zip(hi) {
            *pos = *neg + x;
            *neg -= x;
        }
    }
}

pub(super) fn lookup<const N: usize>(
    bytes: &[u8], x: &[f32], out: &mut [f32], scratch: &mut [[f32; N]], tile: usize,
) {
    let g = N.trailing_zeros() as usize;
    let stride = x.len() / 128 * 18;
    for (t, xs) in x.chunks(tile).enumerate() {
        let tabs = &mut scratch[..xs.len() / g];
        for (a, tab) in xs.chunks_exact(g).zip(tabs.iter_mut()) {
            build(a, tab);
        }
        let base = t * (tile / 128) * 18;
        let end = base + xs.len() / 128 * 18;
        for (row, dst) in bytes.chunks_exact(stride).zip(out.iter_mut()) {
            let mut total = if t == 0 { 0.0 } else { *dst };
            for (b, tables) in row[base..end].chunks_exact(18).zip(tabs.chunks_exact(128/g)) {
                let mut s = [0.0f32; 4];
                for (i, &v) in b[2..].iter().enumerate() {
                    let j = v as usize;
                    s[i % 4] += if N == 16 {
                        tables[2*i][j & 15] + tables[2*i+1][j >> 4]
                    } else {
                        tables[i][j]
                    };
                }
                total += scale(b) * ((s[0]+s[1]) + (s[2]+s[3]));
            }
            *dst = total;
        }
    }
}
