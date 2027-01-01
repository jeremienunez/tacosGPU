//! The SHA-256 of bytes that come in pieces, as the standard FIPS 180-4 states it. The core
//! counts the same figure, for bytes that are all there.

/// The first 32 bits of the fractional parts of the cube roots of the first
/// 64 prime numbers.
const ROUNDS: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// The first 32 bits of the fractional parts of the square roots of the
/// first 8 prime numbers.
const START: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

/// The bytes of a block, and those at the end of the last one that hold a length.
const BLOCK: usize = 64;
const LENGTH: usize = 8;

/// The SHA-256 of what came so far. It holds one block, whatever came.
#[derive(Debug, Clone)]
pub struct Digest {
    state: [u32; 8],
    /// The bytes that came.
    length: u64,
    /// The start of a block whose end has not come.
    waiting: [u8; BLOCK],
}

impl Digest {
    /// The bytes of a SHA-256.
    pub const BYTES: usize = 32;

    /// Nothing came yet.
    pub const fn new() -> Self {
        Self { state: START, length: 0, waiting: [0; BLOCK] }
    }

    /// The bytes that follow those that came, cut anywhere.
    pub fn take(&mut self, mut bytes: &[u8]) {
        let held = self.held();
        self.length = self.length.wrapping_add(bytes.len() as u64);
        if held > 0 {
            let missing = (BLOCK - held).min(bytes.len());
            let (first, rest) = bytes.split_at(missing);
            self.waiting[held..held + missing].copy_from_slice(first);
            if held + missing < BLOCK {
                return;
            }
            mix(&mut self.state, &self.waiting);
            bytes = rest;
        }
        let mut blocks = bytes.chunks_exact(BLOCK);
        for block in &mut blocks {
            mix(&mut self.state, block);
        }
        let rest = blocks.remainder();
        self.waiting[..rest.len()].copy_from_slice(rest);
    }

    /// The bytes of the block that waits for its end.
    fn held(&self) -> usize {
        (self.length % BLOCK as u64) as usize
    }

    /// The SHA-256 of what came. More may come after it.
    pub fn so_far(&self) -> [u8; Self::BYTES] {
        let mut last = self.clone();
        // One bit, then zeros up to the length, which ends a block.
        let mut end = [0_u8; BLOCK];
        end[0] = 0x80;
        let zeros = (2 * BLOCK - LENGTH - 1 - self.held()) % BLOCK;
        last.take(&end[..=zeros]);
        last.take(&self.length.wrapping_mul(8).to_be_bytes());
        let mut digest = [0_u8; Self::BYTES];
        for (place, word) in digest.chunks_exact_mut(4).zip(last.state) {
            place.copy_from_slice(&word.to_be_bytes());
        }
        digest
    }
}

impl Default for Digest {
    fn default() -> Self {
        Self::new()
    }
}

/// Take one block of 64 bytes into the state.
fn mix(state: &mut [u32; 8], block: &[u8]) {
    let mut words = [0_u32; 64];
    for (word, four) in words.iter_mut().zip(block.chunks_exact(4)) {
        *word = u32::from_be_bytes([four[0], four[1], four[2], four[3]]);
    }
    for place in 16..64 {
        let (near, far) = (words[place - 15], words[place - 2]);
        let low = near.rotate_right(7) ^ near.rotate_right(18) ^ (near >> 3);
        let high = far.rotate_right(17) ^ far.rotate_right(19) ^ (far >> 10);
        words[place] =
            words[place - 16].wrapping_add(low).wrapping_add(words[place - 7]).wrapping_add(high);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for (&round, &word) in ROUNDS.iter().zip(&words) {
        let turned = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let chosen = (e & f) ^ (!e & g);
        let first =
            h.wrapping_add(turned).wrapping_add(chosen).wrapping_add(round).wrapping_add(word);
        let turned = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let majority = (a & b) ^ (a & c) ^ (b & c);
        let second = turned.wrapping_add(majority);
        (h, g, f, e) = (g, f, e, d.wrapping_add(first));
        (d, c, b, a) = (c, b, a, first.wrapping_add(second));
    }
    for (kept, new) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *kept = kept.wrapping_add(new);
    }
}
