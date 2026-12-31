//! How far our Q1_0 projections run from what this machine allows.
//!
//! The method is the "decode floor" of Magnitude (see `SOURCES.md`): a projection
//! cannot be faster than the time the machine needs to read its weights. The
//! floor of a pass is `weight bytes / stream rate`, and a method's fraction is
//! `floor / time`. Both sides are measured here, on the same threads.
//!
//! What each file of the folder `floors/` holds:
//!
//! - `team`: threads that start each step together, and the time of each step.
//! - `stream`: the machine line, bytes a second read from memory no cache holds.
//! - `passes`: the projection methods, one stripe of rows per thread, and the
//!   rounds: each one runs every method once, then one pass of the machine line.
//!
//! This file keeps the arguments, the synthetic matrix and the lines printed.
//! The methods `lanes8` and `lut8-panel1024` are those of the edge study.
#[path = "../edge/lab/kernels.rs"]
mod kernels;
#[path = "floors/passes.rs"]
mod passes;
#[path = "floors/stream.rs"]
mod stream;
#[path = "floors/team.rs"]
mod team;

use passes::{Regime, COLS, HOT_ROWS, METHODS, STRIDE};
use tacosgpu_core::Q1_BYTES;

fn random(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}

/// Finite positive binary16 scales and random signs, written in one sequential pass.
fn weights(rows: usize) -> Vec<u8> {
    let mut seed = 0x1675_babe;
    let mut bytes = vec![0u8; rows * STRIDE];
    for block in bytes.chunks_exact_mut(Q1_BYTES) {
        let scale = 0x2000 | (random(&mut seed) & 0xfff) as u16;
        block[..2].copy_from_slice(&scale.to_le_bytes());
        for signs in block[2..].chunks_exact_mut(4) {
            signs.copy_from_slice(&random(&mut seed).to_le_bytes());
        }
    }
    bytes
}

fn input() -> Vec<f32> {
    let mut seed = 0x9b62_4c17;
    (0..COLS)
        .map(|i| {
            let v = random(&mut seed) as i32 as f32 / 2_147_483_648.0;
            if i % 127 == 0 { v * 17.0 } else { v }
        })
        .collect()
}

fn median(samples: &[f64]) -> f64 {
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 0 { (sorted[mid - 1] + sorted[mid]) / 2.0 } else { sorted[mid] }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let cold_mib: usize = args.next().map_or(288, |a| a.parse().expect("cold MiB"));
    let rounds: usize = args.next().map_or(5, |a| a.parse().expect("rounds"));
    let teams: Vec<usize> = args
        .next()
        .map_or(vec![1], |a| a.split(',').map(|t| t.parse().expect("threads")).collect());
    assert!(cold_mib > 0 && rounds > 0 && teams.iter().all(|&t| t > 0), "positive arguments");
    // A whole number of 1,024-row panels for every team: no stripe has a tail.
    let unit = 1024 * teams.iter().copied().fold(1, lcm);
    let rows = ((cold_mib << 20) / STRIDE / unit).max(1) * unit;
    assert!(rows >= HOT_ROWS, "the cold matrix holds the hot one");
    let w = weights(rows);
    let x = input();

    println!("row,cpus,threads,regime,method,bytes,seconds_median,seconds_min,seconds_max,gb_per_s,line_gb_per_s,fraction_of_floor,gweights_per_s_thread,rel_rms_vs_scalar");
    let errors = passes::errors(&w, &x);
    let cpus = allowed();
    for &threads in &teams {
        for regime in [Regime::Cold, Regime::Hot] {
            let run = passes::time(regime, threads, rounds, &w, rows, &x);
            let rate = |bytes: usize, seconds: &[f64]| -> Vec<f64> {
                seconds.iter().map(|s| bytes as f64 / s / 1e9).collect()
            };
            let line = rate(run.line_bytes, &run.seconds[METHODS.len()]);
            let span = |seconds: &[f64]| {
                let low = seconds.iter().copied().fold(f64::INFINITY, f64::min);
                format!("{:.6},{low:.6},{:.6}", median(seconds), seconds.iter().copied().fold(0.0, f64::max))
            };
            println!(
                "line,{cpus},{threads},{},memory,{},{},{:.3},{:.3},1.0000,,",
                regime.name(),
                run.line_bytes,
                span(&run.seconds[METHODS.len()]),
                median(&line),
                median(&line),
            );
            for (method, name) in METHODS.iter().enumerate() {
                let seconds = &run.seconds[method];
                let rates = rate(run.bytes, seconds);
                // The fraction of a round compares a method with the line of the same round.
                let fractions: Vec<f64> = rates.iter().zip(&line).map(|(r, l)| r / l).collect();
                let weights = run.bytes as f64 / Q1_BYTES as f64 * 128.0;
                println!(
                    "pass,{cpus},{threads},{},{name},{},{},{:.3},{:.3},{:.4},{:.3},{:.3e}",
                    regime.name(),
                    run.bytes,
                    span(seconds),
                    median(&rates),
                    median(&line),
                    median(&fractions),
                    weights / median(seconds) / 1e9 / threads as f64,
                    errors[method],
                );
            }
        }
    }
}

/// The processors this run may use, as Linux lists them: `0-7` under `taskset -c 0-7`.
fn allowed() -> String {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            let line = status.lines().find(|line| line.starts_with("Cpus_allowed_list:"))?;
            Some(line.split(':').nth(1)?.trim().replace(',', "+"))
        })
        .unwrap_or_else(|| "unknown".into())
}

fn lcm(a: usize, b: usize) -> usize {
    let gcd = |mut a: usize, mut b: usize| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    a / gcd(a, b) * b
}
