// PTQ1_0 type 143. Each chunk has separate destinations for signs and scales.
// Direct conversion avoids a second staging buffer for intermediate 2-bit codes.
#![deny(unsafe_code)]
#[cfg(test)]
mod tests;

const fn table(target: u8) -> [u64; 256] {
    let mut entries = [0; 256];
    let mut byte = 0;
    while byte < 256 {
        let mut x = byte as u8;
        let mut i = 0;
        while i < 5 {
            if ((x as u16 * 3) >> 8) as u8 == target {
                entries[byte] |= 1 << (i * 8);
            }
            x = x.wrapping_mul(3);
            i += 1;
        }
        byte += 1;
    }
    entries
}

const POS: [u64; 256] = table(2);
const NEG: [u64; 256] = table(0);

#[inline]
fn plane(src: &[u8], dst: &mut [u8], t: &[u64; 256]) {
    // Each group of eight bytes transposes into five rows of eight bits.
    let mut a = 0;
    let mut b = 0;
    let mut c = 0;
    for i in 0..8 {
        a |= t[usize::from(src[i])] << i;
        b |= t[usize::from(src[8 + i])] << i;
        c |= t[usize::from(src[16 + i])] << i;
    }
    for n in 0..5 {
        dst[n * 2] = (a >> (n * 8)) as u8;
        dst[n * 2 + 1] = (b >> (n * 8)) as u8;
        dst[10 + n] = (c >> (n * 8)) as u8;
    }
    let bits = t[usize::from(src[24])] | (t[usize::from(src[25])] << 1);
    dst[15] = (bits | (bits >> 6) | (bits >> 12) | (bits >> 18)) as u8;
}

pub fn convert(input: &[u8], planes: &mut [u8], scales: &mut [u8]) -> bool {
    let blocks = input.len() / 28;
    if blocks == 0
        || input.len() % 28 != 0
        || blocks.checked_mul(32) != Some(planes.len())
        || scales.len() != 2 * blocks
    {
        return false;
    }
    for (i, src) in input.chunks_exact(28).enumerate() {
        if src[27] & 0x7c == 0x7c {
            return false;
        }
        let dst = &mut planes[32 * i..32 * i + 32];
        plane(src, &mut dst[..16], &POS);
        plane(src, &mut dst[16..], &NEG);
        scales[i * 2..i * 2 + 2].copy_from_slice(&src[26..]);
    }
    true
}

#[cfg(target_arch = "wasm32")]
mod tile {
    use std::cell::RefCell;
    const N: usize = 8192;
    thread_local! {
        static BYTES: RefCell<Vec<u8>> = RefCell::new(vec![0;N*62]);
    }
    // Only the owning worker uses these exports. No mutable references
    // survive a call, and the tile is never resized.
    #[allow(unsafe_code)]
    #[no_mangle]
    pub extern "C" fn reserve() -> usize {
        BYTES.with(|m| m.borrow_mut().as_mut_ptr() as usize)
    }
    #[allow(unsafe_code)]
    #[no_mangle]
    pub extern "C" fn unpack(n: usize) -> bool {
        if n == 0 || n > N {
            return false;
        }
        BYTES.with(|m| {
            let mut data = m.borrow_mut();
            let (src, other) = data.split_at_mut(28 * N);
            let (bits, scales) = other.split_at_mut(32 * N);
            super::convert(&src[..28 * n], &mut bits[..32 * n], &mut scales[..2 * n])
        })
    }
}
