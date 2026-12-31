//! The projection methods, one stripe of rows per thread.
use super::kernels::{lanes, lookup};
use super::stream;
use super::team::timed;
use std::hint::black_box;
use tacosgpu_core::{Q1Matrix, Q1_BYTES, Q1_WEIGHTS};

pub(super) const COLS: usize = 2048;
pub(super) const STRIDE: usize = COLS / Q1_WEIGHTS * Q1_BYTES;
/// 576 KiB of weights: they stay in the cache of the core that reads them.
pub(super) const HOT_ROWS: usize = 2048;
const HOT_REPEATS: usize = 64;
const PANEL: usize = 1024;

/// `scalar` and `panel4` are the engine's own; the two others are the edge study's.
pub(super) const METHODS: [&str; 4] = ["scalar", "panel4", "lanes8", "lut8-panel1024"];

#[derive(Clone, Copy)]
pub(super) enum Regime {
    /// Every thread reads its own stripe of a matrix far larger than the caches.
    Cold,
    /// Every thread reads the same small matrix again and again.
    Hot,
}

impl Regime {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Cold => "cold",
            Self::Hot => "hot",
        }
    }
}

struct Stripe<'a> {
    bytes: &'a [u8],
    view: Q1Matrix<'a>,
    output: Vec<f32>,
    tables: Vec<[f32; 256]>,
    repeats: usize,
}

fn project(method: usize, stripe: &mut Stripe, x: &[f32]) {
    let y = stripe.output.as_mut_slice();
    match method {
        0 => stripe.view.gemv_f32(x, y).unwrap(),
        1 => stripe.view.gemv_f32_panel4(x, y).unwrap(),
        2 => lanes(stripe.bytes, x, y),
        // Tables of one 128-column block, rebuilt for each panel of rows: 16 KiB live.
        3 => {
            for (w, out) in stripe.bytes.chunks(PANEL * STRIDE).zip(y.chunks_mut(PANEL)) {
                lookup(w, x, out, &mut stripe.tables, Q1_WEIGHTS);
            }
        }
        _ => panic!("unknown method"),
    }
    black_box(y);
}

fn stripe(bytes: &[u8], repeats: usize) -> Stripe<'_> {
    let rows = bytes.len() / STRIDE;
    Stripe {
        bytes,
        // The scales are checked here, before any timed round.
        view: Q1Matrix::new(rows, COLS, bytes).unwrap(),
        output: vec![0.0; rows],
        tables: vec![[0.0; 256]; Q1_WEIGHTS / 8],
        repeats,
    }
}

/// What one team measured: `seconds[step][round]`, the methods then the machine line.
pub(super) struct Timed {
    pub(super) bytes: usize,
    pub(super) line_bytes: usize,
    pub(super) seconds: Vec<Vec<f64>>,
}

struct Seat<'a> {
    stripe: Stripe<'a>,
    words: Vec<u64>,
}

/// Every round runs each method once, then one pass of the machine line.
pub(super) fn time(
    regime: Regime,
    threads: usize,
    rounds: usize,
    w: &[u8],
    rows: usize,
    x: &[f32],
) -> Timed {
    let share = rows / threads * STRIDE;
    let hot = &w[..HOT_ROWS * STRIDE];
    let bytes = match regime {
        Regime::Cold => share * threads,
        Regime::Hot => hot.len() * HOT_REPEATS * threads,
    };
    let seconds = timed(
        threads,
        rounds,
        METHODS.len() + 1,
        |thread| Seat {
            stripe: match regime {
                Regime::Cold => stripe(&w[thread * share..(thread + 1) * share], 1),
                Regime::Hot => stripe(hot, HOT_REPEATS),
            },
            words: stream::slice(threads, thread),
        },
        |seat, step| {
            if step == METHODS.len() {
                return stream::read(&seat.words);
            }
            for _ in 0..seat.stripe.repeats {
                project(step, &mut seat.stripe, black_box(x));
            }
        },
    );
    Timed { bytes, line_bytes: stream::bytes(threads), seconds }
}

/// Relative RMS difference of each method from `scalar`, on the hot matrix.
pub(super) fn errors(w: &[u8], x: &[f32]) -> Vec<f64> {
    let mut state = stripe(&w[..HOT_ROWS * STRIDE], 1);
    project(0, &mut state, x);
    let gold = state.output.clone();
    let power: f64 = gold.iter().map(|&g| f64::from(g).powi(2)).sum();
    (0..METHODS.len())
        .map(|method| {
            project(method, &mut state, x);
            let error: f64 =
                state.output.iter().zip(&gold).map(|(&y, &g)| f64::from(y - g).powi(2)).sum();
            (error / power).sqrt()
        })
        .collect()
}
