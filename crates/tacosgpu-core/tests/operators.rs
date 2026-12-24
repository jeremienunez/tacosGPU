//! Scenarios of features/operators.feature: the square root and the exponential.
//!
//! The expected words are read from fixtures/operators/row_operators.tsv. A
//! Python oracle writes that file from docs/OPERATORS.md, with no code of the
//! crate, and checks each word against exact arithmetic. Each test counts
//! what it compared: a shortened fixture cannot pass.
#[path = "support/operator_fixture.rs"]
mod fixture;

use fixture::{all_lines, assert_expected, draw, lines, value, word, KINDS};
use tacosgpu_core::{exp_f32, sqrt_f32};

/// Compare the single values of one function; returns how many.
fn singles(kind: &str, function: fn(f32) -> f32) -> usize {
    let cases = lines(kind);
    for fields in &cases {
        assert_expected(fields[0], &[function(value(fields[0]))], fields[1]);
    }
    cases.len()
}

/// Compute the sweeps of one function again; returns how many sweeps and values.
fn sweeps(kind: &str, function: fn(f32) -> f32) -> (usize, usize) {
    let cases = lines(kind);
    let mut values = 0;
    for fields in &cases {
        let step: usize = fields[2].parse().unwrap();
        let results: Vec<f32> = (word(fields[0])..=word(fields[1]))
            .step_by(step)
            .map(|bits| function(f32::from_bits(bits)))
            .collect();
        assert_eq!(results.len().to_string(), fields[3], "{kind}");
        assert_expected(kind, &results, fields[4]);
        values += results.len();
    }
    (cases.len(), values)
}

#[test]
fn bdd_o01_square_root() {
    // Given the values of the oracle. When the root is computed without the
    // standard library. Then every word is the expected one.
    assert_eq!(singles("sqrt", sqrt_f32), 38);
    assert_eq!(sweeps("sqrt_sweep", sqrt_f32), (1, 261_152));
    // And the processor's own square root gives the same word, from the
    // smallest positive float to the largest.
    let mut compared = 0;
    for bits in (1_u32..=0x7f7f_ffff).step_by(2039) {
        let x = f32::from_bits(bits);
        assert_eq!(sqrt_f32(x).to_bits(), x.sqrt().to_bits(), "{bits:08x}");
        compared += 1;
    }
    assert_eq!(compared, 1_049_091);
    // And the values that have no root or are their own.
    assert!(sqrt_f32(-1.0).is_nan() && sqrt_f32(f32::NEG_INFINITY).is_nan());
    assert!(sqrt_f32(f32::NAN).is_nan());
    assert_eq!(sqrt_f32(-0.0).to_bits(), (-0.0_f32).to_bits());
    assert_eq!(sqrt_f32(f32::INFINITY), f32::INFINITY);
}

#[test]
fn bdd_o02_exponential() {
    assert_eq!(singles("exp", exp_f32), 50);
    assert_eq!(sweeps("exp_sweep", exp_f32), (2, 272_875));
    // e^0 is exactly 1; past the two ends the result is infinity or zero.
    assert_eq!(exp_f32(0.0).to_bits(), 1.0_f32.to_bits());
    assert_eq!(exp_f32(f32::INFINITY), f32::INFINITY);
    assert_eq!(exp_f32(f32::NEG_INFINITY).to_bits(), 0);
    assert!(exp_f32(f32::NAN).is_nan());
}

#[test]
fn fixture_has_only_known_lines() {
    let all = all_lines();
    assert_eq!(all.len(), 123);
    assert!(all.iter().all(|fields| KINDS.contains(&fields[0])));
}

#[test]
fn drawn_rows_are_the_documented_ones() {
    // The four words of fixtures/operators/README.md, pinned in the Python test too.
    let words: Vec<u32> = draw(4, 0x9e37_79b9, -4.0, 4.0).iter().map(|v| v.to_bits()).collect();
    assert_eq!(words, [0xbfbb_cee8, 0x4040_5caa, 0xbe08_ce20, 0xc07c_f8b0]);
}
