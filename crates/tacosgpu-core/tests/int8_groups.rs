//! Scenario q23 of features/quantization.feature: activations rounded to 8 bits by
//! groups, held against fixtures/hybrid/int8_groups.tsv, which scripts/hybrid_records.py
//! writes with the rule of the records of the hybrid reference.
use tacosgpu_core::{int8_groups, int8_round_f32, Error};

const RECORD: &str = include_str!("../../../fixtures/hybrid/int8_groups.tsv");

struct Case {
    name: &'static str,
    size: usize,
    values: Vec<f32>,
    steps: Vec<i8>,
    scales: Vec<f64>,
}

fn words<const N: usize>(hex: &str) -> impl Iterator<Item = [u8; N]> + '_ {
    assert_eq!(hex.len() % (2 * N), 0);
    let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
    (0..hex.len() / (2 * N)).map(move |word| core::array::from_fn(|i| byte(2 * (word * N + i))))
}

fn cases() -> Vec<Case> {
    let lines = RECORD.lines().filter(|line| !line.starts_with('#'));
    let cases: Vec<Case> = lines
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            Case {
                name: fields[0],
                size: fields[1].parse().unwrap(),
                values: words(fields[2]).map(f32::from_be_bytes).collect(),
                steps: fields[3].split(',').map(|step| step.parse().unwrap()).collect(),
                scales: words(fields[4]).map(f64::from_be_bytes).collect(),
            }
        })
        .collect();
    assert_eq!(cases.len(), 9);
    cases
}

fn case(name: &str) -> Case {
    cases().into_iter().find(|case| case.name == name).unwrap()
}

#[test]
fn bdd_q23_int8_groups() {
    for case in cases() {
        let (mut steps, mut scales) =
            (vec![77_i8; case.values.len()], vec![7.0_f64; case.scales.len()]);
        int8_groups(&case.values, case.size, &mut steps, &mut scales).unwrap();
        // Each whole number and each scale is that of the Python record.
        assert_eq!(steps, case.steps, "{}", case.name);
        let bits = |scales: &[f64]| scales.iter().map(|scale| scale.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&scales), bits(&case.scales), "{}", case.name);
        // In place, each value becomes what its step stands for, rounded once to 32 bits.
        let mut rounded = case.values.clone();
        int8_round_f32(&mut rounded, case.size).unwrap();
        for (at, value) in rounded.iter().enumerate() {
            let stood = (f64::from(steps[at]) * scales[at / case.size]) as f32;
            assert_eq!(value.to_bits(), stood.to_bits(), "{}", case.name);
        }
        for (group, values) in case.values.chunks_exact(case.size).enumerate() {
            let peak = values.iter().fold(0.0_f32, |peak, value| peak.max(value.abs()));
            // No finite group gives an infinite scale, and only a null group a null one.
            assert!(
                scales[group].is_finite() && (scales[group] > 0.0) == (peak > 0.0),
                "{}",
                case.name
            );
            assert_eq!(scales[group], f64::from(peak) / 127.0, "{}", case.name);
            let found = &steps[group * case.size..][..case.size];
            assert_eq!(
                found.iter().any(|&step| step.unsigned_abs() == 127),
                peak > 0.0,
                "{}",
                case.name
            );
            for (&step, &value) in found.iter().zip(values) {
                assert!(step == 0 || (step < 0) == value.is_sign_negative(), "{}", case.name);
                // A value is rebuilt within half a step.
                let gap = (f64::from(step) * scales[group] - f64::from(value)).abs();
                assert!(gap <= scales[group] / 2.0, "{}: {value:e}", case.name);
            }
        }
    }
    // The cases that the scenario names are in the record, as it describes them.
    assert!(case("null").values.iter().all(|&value| value == 0.0));
    assert_eq!(case("lone").values.iter().filter(|&&value| value != 0.0).count(), 1);
    assert!(case("subnormal").values.iter().all(|value| !value.is_normal()));
    let ends = case("both_ends");
    assert_eq!((ends.values[0], ends.values[1]), (f32::MAX, f32::MIN));
    assert_eq!(ends.scales[0], f64::from(f32::MAX) / 127.0);
    // Half way between two whole numbers goes to the even one, with either sign.
    let half_way = case("half_way");
    assert_eq!(half_way.scales, [1.0]);
    for (&value, &step) in half_way.values.iter().zip(&half_way.steps).skip(1) {
        assert_eq!(value.abs().fract(), 0.5);
        assert_eq!(step % 2, 0, "{value}");
        assert_eq!((f32::from(step) - value).abs(), 0.5, "{value}");
    }
    assert_eq!(case("beside_half_way").steps, [127, 0, 1, 2, 3, 63, 64]);
    // What cannot be rounded is refused before anything is written.
    let (mut steps, mut scales) = ([77_i8; 8], [7.0_f64; 4]);
    let refused = [
        (&[1.0_f32; 8][..], 0, 8, 4, Error::InvalidShape),
        (&[1.0; 8], 3, 8, 2, Error::InvalidShape),
        (&[1.0; 8], 16, 8, 1, Error::InvalidShape),
        (&[], 4, 0, 0, Error::InvalidShape),
        (&[1.0; 8], 4, 7, 2, Error::InvalidLength),
        (&[1.0; 8], 4, 8, 3, Error::InvalidLength),
        (&[1.0; 8], 2, 8, 2, Error::InvalidLength),
        (&[1.0, 2.0, f32::NAN, 1.0], 2, 4, 2, Error::NonFiniteInput),
        (&[1.0, 2.0, 1.0, f32::NEG_INFINITY], 2, 4, 2, Error::NonFiniteInput),
    ];
    for (values, size, lent, groups, expected) in refused {
        let found = int8_groups(values, size, &mut steps[..lent], &mut scales[..groups]);
        assert_eq!(found, Err(expected), "{values:?} by {size}");
        assert!(steps.iter().all(|&step| step == 77) && scales.iter().all(|&scale| scale == 7.0));
    }
}
