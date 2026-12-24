//! Isolated Q1_0 experiments. All candidate functions assume validated shapes,
//! finite moderate inputs and prevalidated payloads. No production dispatch.
//!
//! What each file of the folder `lab/` holds:
//!
//! - `kernels`: the projection methods that the study compares.
//! - `case`: one matrix with its input, the eight methods and their check
//!   against an independent reference.
//! - `fixture`: the synthetic weights and inputs of a shape.
//!
//! This file keeps the shapes, the two exported functions and the timing loop.
//! The `path` attributes let it be compiled alone and as a module of `replay.rs`.
#[path = "lab/case.rs"]
mod case;
#[path = "lab/fixture.rs"]
mod fixture;
#[path = "lab/kernels.rs"]
mod kernels;

pub(crate) use case::Case;
use fixture::fixture;
use std::cell::RefCell;
#[cfg(not(target_arch = "wasm32"))]
use std::hint::black_box;

const SHAPES: [(usize, usize); 6] = [
    (16, 2048), (1024, 2048), (2048, 2048), (6144, 2048), (2048, 6144), (151669, 2048),
];
const VARIANTS: usize = 8;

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
