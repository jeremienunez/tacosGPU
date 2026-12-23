//! Isolated Q1_0 experiments. All candidate functions assume validated shapes,
//! finite moderate inputs and prevalidated payloads. No production dispatch.
use std::cell::RefCell;
use std::hint::black_box;
use std::sync::OnceLock;
use tacosgpu_core::{Q1Matrix, Q1_BYTES, Q1_WEIGHTS};

const SHAPES: [(usize, usize); 6] = [
    (16, 2048), (1024, 2048), (2048, 2048), (6144, 2048), (2048, 6144), (151669, 2048),
];
const VARIANTS: usize = 8;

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
fn lanes(w: &[u8], x: &[f32], y: &mut [f32]) {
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

fn lookup<const N: usize>(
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

pub(crate) struct Case<'a> {
    w: &'a [u8],
    view: Q1Matrix<'a>,
    x: Vec<f32>,
    pub(crate) y: Vec<f32>,
    t4: Vec<[f32; 16]>,
    t8: Vec<[f32; 256]>,
}

impl<'a> Case<'a> {
    pub(crate) fn new(rows: usize, k: usize, w: &'a [u8], x: Vec<f32>) -> Self {
        assert_eq!(x.len(), k);
        Self {
            w, x, view: Q1Matrix::new(rows, k, w).unwrap(), y: vec![0.0; rows],
            t4: vec![[0.0; 16]; k / 4], t8: vec![[0.0; 256]; k / 8],
        }
    }

    #[inline(never)]
    pub(crate) fn project(&mut self, mode: usize) {
        let x = black_box(self.x.as_slice());
        let y = self.y.as_mut_slice();
        if mode == 0 {
            self.view.gemv_f32(x, y).unwrap();
        } else {
            assert!(x.iter().all(|v| v.is_finite()));
            match mode {
                1 => lanes(self.w, x, y),
                2 => lookup(self.w, x, y, &mut self.t4, x.len()),
                3 => lookup(self.w, x, y, &mut self.t4, 512),
                4 => lookup(self.w, x, y, &mut self.t8, x.len()),
                5 => lookup(self.w, x, y, &mut self.t8, 128),
                // Bound the weight working set of the strided K-major sweep.
                // Rebuild tables within each panel, keeping only 16 KiB live.
                6 | 7 => {
                    let panel = if mode == 6 { 256 } else { 1024 };
                    let bytes = (x.len() / 128) * 18 * panel;
                    for (w, out) in self.w.chunks(bytes).zip(y.chunks_mut(panel)) {
                        lookup(w, x, out, &mut self.t8[..16], 128);
                    }
                }
                _ => panic!("unknown mode"),
            }
            assert!(y.iter().all(|v| v.is_finite()));
        }
        black_box(y);
    }

    // Independent reference via public decode, f64 accumulation and sum of magnitudes.
    fn reference(&self, row: usize, tmp: &mut [f32]) -> (f64, f64) {
        self.view.decode_row(row, tmp).unwrap();
        tmp.iter().zip(&self.x).fold((0., 0.), |(dot, mass), (&w, &v)| {
            let p = w as f64 * v as f64;
            (dot + p, mass + p.abs())
        })
    }

    fn verify(&mut self) -> f64 {
        let mut max_err = 0.0f64;
        let mut tmp = vec![0.0; self.x.len()];
        let n = self.y.len().min(33);
        let reference: Vec<_> = (0..n).map(|i| {
            let row = i * (self.y.len()-1) / (n-1);
            (row, self.reference(row, &mut tmp))
        }).collect();
        for m in 0..VARIANTS {
            self.project(m);
            for &(i, (gold, mass)) in &reference {
                let e = (gold - self.y[i] as f64).abs() / mass.max(1e-30);
                assert!(e < 2e-6, "mode {m}, row {i}, normalized error {e}");
                max_err = max_err.max(e);
            }
        }
        max_err
    }
}

fn random(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}

fn fixture(rows: usize, k: usize) -> Case<'static> {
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

thread_local! {
    static STATE: RefCell<Option<Case<'static>>> = const { RefCell::new(None) };
}

#[no_mangle]
pub extern "C" fn prepare(idx: usize) -> f64 {
    let (rows, k) = SHAPES[idx];
    let mut case = fixture(rows, k);
    let err = case.verify();
    STATE.with(|s| *s.borrow_mut() = Some(case));
    err
}

#[no_mangle]
pub extern "C" fn batch(mode: usize, repeats: usize) -> f32 {
    STATE.with(|s| {
        let mut borrow = s.borrow_mut();
        let c = borrow.as_mut().unwrap();
        for _ in 0..repeats { c.project(mode); }
        c.y[0]
    })
}

#[cfg(not(target_arch="wasm32"))]
fn main() {
    for (i, &(rows, k)) in SHAPES.iter().enumerate() {
        let error = prepare(i);
        let n = 33_554_432_usize.div_ceil(rows*k);
        for r in 0..19 {
            let mut us = [0.0; VARIANTS];
            for j in 0..VARIANTS {
                let mode = (j + r) % VARIANTS;
                let start = std::time::Instant::now();
                black_box(batch(mode, n));
                us[mode] = start.elapsed().as_secs_f64() * 1e6 / n as f64;
            }
            if r >= 3 {
                println!("SAMPLE {rows} {k} {} {error:e} {us:?}", r-3);
            }
        }
    }
}
