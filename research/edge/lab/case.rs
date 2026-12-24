//! One matrix with its input: the eight methods and their check against an independent reference.
use super::kernels::{lanes, lookup};
use super::VARIANTS;
use std::hint::black_box;
use tacosgpu_core::Q1Matrix;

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

    pub(super) fn verify(&mut self) -> f64 {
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
