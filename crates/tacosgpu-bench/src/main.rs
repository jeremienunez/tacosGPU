//! Synthetic kernel benchmark. No claim about end-to-end LLM throughput.
use std::{hint::black_box, time::Instant};
use tacosgpu_core::{ActivationBlock, Format, PackedMatrix, GROUP_SIZE};

fn parse(arg: Option<String>, default: usize, max: usize) -> usize {
    match arg {
        None => default,
        Some(s) => s
            .parse::<usize>()
            .ok()
            .filter(|n| *n > 0 && *n <= max)
            .expect("positive integer within documented argument bounds"),
    }
}

fn median(mut samples: Vec<f64>) -> f64 {
    samples.sort_by(f64::total_cmp);
    let mid = samples.len() / 2;
    if samples.len() % 2 == 0 {
        (samples[mid - 1] + samples[mid]) / 2.0
    } else {
        samples[mid]
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let rows = parse(args.next(), 512, 4096);
    let cols = parse(args.next(), 2048, 8192);
    let iters = parse(args.next(), 20, 1000);
    let format = match args.next().as_deref() {
        None | Some("binary") => Format::Binary,
        Some("ternary") => Format::Ternary,
        _ => panic!("format: binary or ternary"),
    };
    assert!(args.next().is_none(), "usage: [rows] [cols] [iters] [binary|ternary]");
    let groups = cols.div_ceil(GROUP_SIZE);
    let (per_byte, bits) = if format == Format::Binary { (8, 1) } else { (4, 2) };
    let row_bytes = cols.div_ceil(per_byte);
    let mut packed = vec![0_u8; rows * row_bytes];
    let mut state = 0x1234_5678_u32;
    for r in 0..rows {
        for c in 0..cols {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let code = if format == Format::Binary { (state >> 29) & 1 } else { (state >> 16) % 3 };
            packed[r * row_bytes + c / per_byte] |= (code as u8) << ((c % per_byte) * bits);
        }
    }
    let scales = vec![0.125_f32; rows * groups];
    let activation_scales = vec![0.0625_f32; groups];
    let input: Vec<i8> = (0..cols).map(|i| (i.wrapping_mul(73) % 256) as u8 as i8).collect();
    let matrix = PackedMatrix::new(format, rows, cols, &packed, &scales).unwrap();
    let mut reference = vec![0.0; rows];
    let mut candidate = vec![0.0; rows];
    let mut workspace = vec![ActivationBlock::default(); groups];
    for _ in 0..3 {
        matrix.gemv_i8_reference(&input, &activation_scales, &mut reference).unwrap();
        matrix
            .gemv_i8_popcount(&input, &activation_scales, &mut workspace, &mut candidate)
            .unwrap();
    }
    assert_eq!(reference, candidate, "candidate differs from reference");
    let mut samples_ref = Vec::with_capacity(iters);
    let mut samples_pop = Vec::with_capacity(iters);
    for i in 0..iters {
        // Alternate order to reduce systematic warm-cache/order bias.
        for use_pop in [i % 2 == 0, i % 2 != 0] {
            let start = Instant::now();
            if use_pop {
                matrix
                    .gemv_i8_popcount(
                        black_box(&input),
                        &activation_scales,
                        &mut workspace,
                        &mut candidate,
                    )
                    .unwrap();
                black_box(&candidate);
                samples_pop.push(start.elapsed().as_secs_f64());
            } else {
                matrix
                    .gemv_i8_reference(black_box(&input), &activation_scales, &mut reference)
                    .unwrap();
                black_box(&reference);
                samples_ref.push(start.elapsed().as_secs_f64());
            }
        }
    }
    assert_eq!(reference, candidate);
    println!("{{\"benchmark\":\"synthetic_gemv\",\"format\":\"{format:?}\",\"arch\":\"{}\",\"rows\":{rows},\"cols\":{cols},\"iterations\":{iters},\"reference_median_s\":{},\"popcount_median_s\":{},\"weights_bytes\":{},\"scales_bytes\":{},\"activation_workspace_bytes\":{},\"equal\":true}}",
        std::env::consts::ARCH, median(samples_ref), median(samples_pop), packed.len(),
        scales.len() * core::mem::size_of::<f32>(), workspace.len() * core::mem::size_of::<ActivationBlock>());
}

#[cfg(test)]
mod tests {
    use super::median;

    #[test]
    fn median_of_odd_and_even_samples() {
        assert_eq!(median(vec![2.0]), 2.0);
        assert_eq!(median(vec![7.0, 1.0, 3.0]), 3.0);
        assert_eq!(median(vec![9.0, 4.0, 2.0, 1.0]), 3.0);
    }
}
