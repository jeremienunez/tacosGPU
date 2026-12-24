//! Scenarios of features/operators.feature: the square root, the exponential
//! and the four operators on one row of values.
//!
//! The expected words are read from fixtures/operators/row_operators.tsv. A
//! Python oracle writes that file from docs/OPERATORS.md, with no code of the
//! crate, and checks each word against exact arithmetic. Each test counts
//! what it compared: a shortened fixture cannot pass.
#[path = "support/operator_fixture.rs"]
mod fixture;

use fixture::{all_lines, assert_expected, draw, lines, row, value, word, KINDS};
use tacosgpu_core::{add_f32, exp_f32, rms_norm_f32, softmax_f32, sqrt_f32, swiglu_f32, Error};

const LARGEST: f32 = f32::MAX;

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
    // 59 values. Nine of them are the only floats whose result changes when k
    // is cut instead of rounded, or when the sum is two terms shorter.
    assert_eq!(singles("exp", exp_f32), 59);
    assert_eq!(sweeps("exp_sweep", exp_f32), (2, 272_875));
    // e^0 is exactly 1; past the two ends the result is infinity or zero.
    assert_eq!(exp_f32(0.0).to_bits(), 1.0_f32.to_bits());
    assert_eq!(exp_f32(f32::INFINITY), f32::INFINITY);
    assert_eq!(exp_f32(f32::NEG_INFINITY).to_bits(), 0);
    assert!(exp_f32(f32::NAN).is_nan());
}

/// How many steps of the last 32-bit digit of `exact` separate it from `value`.
fn steps_from(value: f32, exact: f64) -> f64 {
    let step = 2.0_f64.powi(exact.abs().log2().floor() as i32 - 23);
    (f64::from(value) - exact).abs() / step
}

/// What the operator must not compute: squares kept in 64 bits, or a mean
/// still in 64 bits when epsilon is added.
enum Otherwise {
    WideSquares,
    WideMean,
}

/// The words of one row normalized that other way.
fn normalized_otherwise(how: &Otherwise, row: &[f32], gain: &[f32], epsilon: f32) -> Vec<u32> {
    let mut sum = 0.0_f64;
    for &x in row {
        sum += match how {
            Otherwise::WideSquares => f64::from(x) * f64::from(x),
            Otherwise::WideMean => f64::from(x * x),
        };
    }
    let mean = sum / row.len() as f64;
    let level = match how {
        Otherwise::WideSquares => mean as f32 + epsilon,
        Otherwise::WideMean => (mean + f64::from(epsilon)) as f32,
    };
    let scale = 1.0 / level.sqrt();
    row.iter().zip(gain).map(|(&x, &g)| (x * scale * g).to_bits()).collect()
}

#[test]
fn bdd_o03_rms_norm() {
    let cases = lines("rms_norm");
    let (mut compared, mut told_apart, mut lost) = (0, 0, 0);
    for fields in &cases {
        // Given a gain, an epsilon and one or several rows of values.
        let (epsilon, gain, before) = (value(fields[1]), row(fields[2]), row(fields[3]));
        // When they are normalized in place.
        let mut values = before.clone();
        rms_norm_f32(&mut values, &gain, epsilon).unwrap();
        // Then every word is the expected one.
        assert_expected(fields[0], &values, fields[4]);
        compared += values.len();
        // And a product under the smallest normal float loses its digits: the
        // smallest value, the largest gain and an epsilon of 4 give zero,
        // 16,777,215 steps under the exact result.
        if fields[0] == "product_under_the_smallest_normal" {
            let (x, g) = (f64::from(before[0]), f64::from(gain[0]));
            let exact = x / (x * x + f64::from(epsilon)).sqrt() * g;
            assert_eq!((before[0].to_bits(), gain[0], epsilon), (1, LARGEST, 4.0));
            assert_eq!((values[0], steps_from(values[0], exact)), (0.0, 16_777_215.0));
            lost += 1;
        }
        // And the squares, then their mean, are rounded to 32 bits: kept in
        // 64 bits, they give other words on the rows chosen to show it.
        let other = match fields[0] {
            "squares_in_32_bits" | "squares_in_32_bits_width_2048" => Otherwise::WideSquares,
            "mean_rounded_before_epsilon" => Otherwise::WideMean,
            _ => continue,
        };
        assert_eq!(gain.len(), before.len(), "{}", fields[0]);
        let words = normalized_otherwise(&other, &before, &gain, epsilon);
        let differ = words.iter().zip(&values).filter(|(w, v)| **w != v.to_bits()).count();
        assert!(differ > 0, "{}", fields[0]);
        told_apart += differ;
    }
    // 15 cases, with rows of 2048 values and 16 rows of 128. In three of
    // them, 2 values of 2 and 1514 of 2048 have another word with 64-bit
    // squares, and 2 of 2 with a 64-bit mean.
    assert_eq!((cases.len(), compared, told_apart, lost), (15, 6183, 2 + 1514 + 2, 1));
}

#[test]
fn bdd_o04_swiglu() {
    let cases = lines("swiglu");
    let (mut compared, mut far_under, mut lost) = (0, 0, 0);
    for fields in &cases {
        let (gate, up) = (row(fields[1]), row(fields[2]));
        let mut values = gate.clone();
        swiglu_f32(&mut values, &up).unwrap();
        assert_expected(fields[0], &values, fields[3]);
        // A gate at -88.73 or under gives a zero.
        for (&g, &y) in gate.iter().zip(&values) {
            if g <= -88.73 {
                assert_eq!(y, 0.0, "{}", fields[0]);
                far_under += 1;
            }
        }
        // And a quotient under the smallest normal float loses its digits:
        // the smallest gate and the largest value give zero, 16,777,215 steps
        // under the exact result.
        if fields[0] == "quotient_under_the_smallest_normal" {
            let (g, u) = (f64::from(gate[0]), f64::from(up[0]));
            let exact = g / (1.0 + (-g).exp()) * u;
            assert_eq!((gate[0].to_bits(), up[0]), (1, LARGEST));
            assert_eq!((values[0], steps_from(values[0], exact)), (0.0, 16_777_215.0));
            lost += 1;
        }
        compared += values.len();
    }
    // 6 cases; one has the 6144 values of the feed-forward.
    assert_eq!((cases.len(), compared, far_under, lost), (6, 6169, 4, 1));
}

#[test]
fn bdd_o05_softmax() {
    let cases = lines("softmax");
    let mut compared = 0;
    for fields in &cases {
        let mut values = row(fields[1]);
        softmax_f32(&mut values).unwrap();
        assert_expected(fields[0], &values, fields[2]);
        // Every probability is between 0 and 1, and they add up to 1 within 2^-22.
        assert!(values.iter().all(|p| (0.0..=1.0).contains(p)), "{}", fields[0]);
        let sum: f64 = values.iter().map(|&p| f64::from(p)).sum();
        assert!((sum - 1.0).abs() <= 1.0 / 4_194_304.0, "{}: {sum}", fields[0]);
        compared += values.len();
    }
    // 10 cases; the last two have 512 and 4096 scores.
    assert_eq!((cases.len(), compared), (10, 4642));
}

#[test]
fn bdd_o06_residual_add() {
    let cases = lines("add");
    let mut compared = 0;
    for fields in &cases {
        let mut state = row(fields[1]);
        add_f32(&mut state, &row(fields[2])).unwrap();
        assert_expected(fields[0], &state, fields[3]);
        compared += state.len();
    }
    assert_eq!((cases.len(), compared), (6, 2065));
}

/// The operator must refuse with this error and leave the values as they were.
fn refused<const N: usize>(
    mut values: [f32; N],
    operate: impl FnOnce(&mut [f32]) -> Result<(), Error>,
    error: Error,
) {
    let before = values.map(f32::to_bits);
    assert_eq!(operate(&mut values), Err(error));
    assert_eq!(values.map(f32::to_bits), before);
}

#[test]
fn bdd_o07_operator_refusals() {
    let (inf, nan) = (f32::INFINITY, f32::NAN);
    // Lengths: no value, no gain, values that are not whole rows.
    refused([], |v| rms_norm_f32(v, &[1.0], 0.0), Error::InvalidLength);
    refused([1.0], |v| rms_norm_f32(v, &[], 0.0), Error::InvalidLength);
    refused([1.0, 2.0, 3.0], |v| rms_norm_f32(v, &[1.0, 1.0], 0.0), Error::InvalidLength);
    refused([], |v| swiglu_f32(v, &[]), Error::InvalidLength);
    refused([1.0], |v| swiglu_f32(v, &[1.0, 2.0]), Error::InvalidLength);
    refused([], softmax_f32, Error::InvalidLength);
    refused([], |v| add_f32(v, &[]), Error::InvalidLength);
    refused([1.0], |v| add_f32(v, &[]), Error::InvalidLength);
    // Epsilon, then gain, then values: each is refused under its own name.
    for epsilon in [-1e-6, inf, -inf, nan] {
        refused([1.0], |v| rms_norm_f32(v, &[1.0], epsilon), Error::InvalidEpsilon);
    }
    for gain in [inf, -inf, nan] {
        refused([1.0], |v| rms_norm_f32(v, &[gain], 0.0), Error::InvalidScale);
    }
    for bad in [inf, -inf, nan] {
        refused([1.0, bad], |v| rms_norm_f32(v, &[1.0, 1.0], 0.0), Error::NonFiniteInput);
        refused([1.0, bad], |v| swiglu_f32(v, &[1.0, 1.0]), Error::NonFiniteInput);
        refused([1.0, 2.0], |v| swiglu_f32(v, &[bad, 1.0]), Error::NonFiniteInput);
        refused([0.0, bad], softmax_f32, Error::NonFiniteInput);
        refused([1.0, bad], |v| add_f32(v, &[1.0, 1.0]), Error::NonFiniteInput);
        refused([1.0, 2.0], |v| add_f32(v, &[1.0, bad]), Error::NonFiniteInput);
    }
    // A valid first row and a bad value in the second: nothing is written,
    // the first row included.
    for bad in [nan, inf, -inf] {
        let rows = [3.0, 4.0, 1.0, bad];
        refused(rows, |v| rms_norm_f32(v, &[1.0, 1.0], 0.0), Error::NonFiniteInput);
        // The same for a bad value that comes late in the other row of the
        // gated activation: the first value is not written.
        refused([1.0, 2.0], |v| swiglu_f32(v, &[1.0, bad]), Error::NonFiniteInput);
    }
    // When several things are wrong, they are looked for in that order.
    refused([nan, 1.0, 2.0], |v| rms_norm_f32(v, &[inf, 1.0], -1.0), Error::InvalidLength);
    refused([nan], |v| rms_norm_f32(v, &[inf], -1.0), Error::InvalidEpsilon);
    refused([nan], |v| rms_norm_f32(v, &[inf], 0.0), Error::InvalidScale);
    refused([nan], |v| swiglu_f32(v, &[1.0, 2.0]), Error::InvalidLength);
    refused([nan], |v| add_f32(v, &[]), Error::InvalidLength);
    // A result that leaves the 32-bit range is refused, never returned.
    let overflow = Err(Error::NonFiniteOutput);
    assert_eq!(rms_norm_f32(&mut [0.0, 0.0], &[1.0, 1.0], 0.0), overflow);
    assert_eq!(rms_norm_f32(&mut [1e30], &[1.0], 1e-6), overflow);
    assert_eq!(rms_norm_f32(&mut [1.5e19], &[1.0], 2e38), overflow);
    assert_eq!(rms_norm_f32(&mut [2.0, 0.0], &[LARGEST, 1.0], 0.0), overflow);
    assert_eq!(swiglu_f32(&mut [LARGEST], &[2.0]), overflow);
    assert_eq!(add_f32(&mut [LARGEST], &[LARGEST]), overflow);
    // The same values within the range are accepted.
    assert_eq!(rms_norm_f32(&mut [0.0, 0.0], &[1.0, 1.0], 1e-6), Ok(()));
    assert_eq!(rms_norm_f32(&mut [1.0], &[LARGEST], 0.0), Ok(()));
    assert_eq!(add_f32(&mut [LARGEST], &[-LARGEST]), Ok(()));
}

#[test]
fn fixture_has_only_known_lines() {
    let all = all_lines();
    assert_eq!(all.len(), 137);
    assert!(all.iter().all(|fields| KINDS.contains(&fields[0])));
}

#[test]
fn drawn_rows_are_the_documented_ones() {
    // The four words of fixtures/operators/README.md, pinned in the Python test too.
    let words: Vec<u32> = draw(4, 0x9e37_79b9, -4.0, 4.0).iter().map(|v| v.to_bits()).collect();
    assert_eq!(words, [0xbfbb_cee8, 0x4040_5caa, 0xbe08_ce20, 0xc07c_f8b0]);
}
