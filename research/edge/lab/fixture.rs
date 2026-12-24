//! The synthetic weights and inputs of a shape. The weights are generated once and reused.
use super::case::Case;
use std::sync::OnceLock;
use tacosgpu_core::{Q1Matrix, Q1_BYTES, Q1_WEIGHTS};

fn random(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}

pub(super) fn fixture(rows: usize, k: usize) -> Case<'static> {
    static DATA: OnceLock<Vec<u8>> = OnceLock::new();
    let data = DATA.get_or_init(|| {
        let mut seed = 0x1675babe;
        let mut w = vec![0u8; Q1Matrix::byte_len(151669, 2048).unwrap()];
        for b in w.chunks_exact_mut(Q1_BYTES) {
            let h = 0x2000 | ((random(&mut seed) & 0xfff) as u16);
            b[..2].copy_from_slice(&h.to_le_bytes());
            for v in b[2..].chunks_exact_mut(4) {
                v.copy_from_slice(&random(&mut seed).to_le_bytes());
            }
        }
        w
    });
    let mut seed = 0x9b624c17;
    let x = (0..k).map(|i| {
        let v = random(&mut seed) as i32 as f32 / 2147483648.;
        if i % 127 == 0 { v * 17.0 } else { v }
    }).collect();
    Case::new(rows, k, &data[..rows * (k / Q1_WEIGHTS) * Q1_BYTES], x)
}
