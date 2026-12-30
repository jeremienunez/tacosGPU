//! Scenarios h02 and h12 of features/hybrid.feature: a row turned by the normalized
//! Walsh-Hadamard matrix by groups, with one sign per value. The expected values come
//! from the matrix written out here, entry by entry, in 64 bits.
#[path = "support/ternary.rs"]
mod ternary;

use tacosgpu_core::{fold_f32, unfold_f32, Error, SignRow};
use ternary::{bound, Draw};

/// Row length and group: rows of 128 to 4,096 values, groups of 1 to 4,096.
const SHAPES: [(usize, usize); 10] = [
    (128, 1),
    (128, 2),
    (128, 128),
    (256, 64),
    (384, 128),
    (512, 512),
    (1024, 256),
    (2560, 512),
    (4096, 32),
    (4096, 4096),
];

fn stored(signs: &[i32]) -> Vec<u8> {
    signs.iter().flat_map(|sign| sign.to_le_bytes()).collect()
}

/// Entry (r, c) of the matrix of a group: (-1)^popcount(r & c) / sqrt(group).
fn written_out(values: &[f64], group: usize) -> Vec<f64> {
    let entry = |r: usize, c: usize| if (r & c).count_ones() % 2 == 1 { -1.0 } else { 1.0 };
    let turned = |part: &[f64], r: usize| {
        part.iter().enumerate().map(|(c, &x)| entry(r, c) * x).sum::<f64>() / (group as f64).sqrt()
    };
    values.chunks_exact(group).flat_map(|part| (0..group).map(move |r| turned(part, r))).collect()
}

/// The largest gap between two rows, by the largest magnitude of the wanted one.
fn gap(found: &[f32], wanted: &[f64]) -> f64 {
    assert_eq!(found.len(), wanted.len());
    let scale = wanted.iter().fold(0.0_f64, |scale, value| scale.max(value.abs()));
    let gaps = found.iter().zip(wanted).map(|(&seen, &value)| (f64::from(seen) - value).abs());
    gaps.fold(0.0_f64, f64::max) / scale
}

fn norm(values: &[f32]) -> f64 {
    values.iter().map(|&value| f64::from(value) * f64::from(value)).sum::<f64>().sqrt()
}

fn drawn(draw: &mut Draw, len: usize) -> (Vec<f32>, Vec<i32>) {
    let value = |draw: &mut Draw| {
        (draw.next() as f32 / 2.0_f32.powi(31) - 1.0) * 2.0_f32.powi(draw.below(9) as i32 - 4)
    };
    (
        (0..len).map(|_| value(draw)).collect(),
        (0..len).map(|_| 1 - 2 * draw.below(2) as i32).collect(),
    )
}

#[test]
fn bdd_h02_rotation() {
    let limit = bound("rotation", "scaled");
    let (mut draw, mut worst) = (Draw(2), 0.0_f64);
    for (len, group) in SHAPES {
        let (x, signs) = drawn(&mut draw, len);
        let bytes = stored(&signs);
        let row = SignRow::new(&bytes).unwrap();
        assert_eq!((row.len(), row.is_empty()), (len, false));
        let exact: Vec<f64> = x.iter().map(|&value| f64::from(value)).collect();
        let signed: Vec<f64> =
            exact.iter().zip(&signs).map(|(&value, &sign)| value * f64::from(sign)).collect();
        // Each value is that of the matrix written out: signs first, then the matrix.
        let mut turned = x.clone();
        fold_f32(&mut turned, Some(row), group).unwrap();
        worst = worst.max(gap(&turned, &written_out(&signed, group)));
        // The inverse rotation gives the starting row back.
        let mut back = turned.clone();
        unfold_f32(&mut back, Some(row), group).unwrap();
        worst = worst.max(gap(&back, &exact));
        // The inverse alone: the matrix first, then the signs. Without signs: the matrix.
        let mut plain = x.clone();
        unfold_f32(&mut plain, Some(row), group).unwrap();
        let wanted: Vec<f64> = written_out(&exact, group)
            .iter()
            .zip(&signs)
            .map(|(&value, &sign)| value * f64::from(sign))
            .collect();
        worst = worst.max(gap(&plain, &wanted));
        for turn in [fold_f32, unfold_f32] {
            let mut bare = x.clone();
            turn(&mut bare, None, group).unwrap();
            worst = worst.max(gap(&bare, &written_out(&exact, group)));
        }
        assert!(worst <= limit, "{len} values by {group}: {worst:e}");
        if group == 1 {
            assert!(turned.iter().zip(&signed).all(|(&seen, &value)| f64::from(seen) == value));
        }
    }
    assert!(worst > 0.0, "{worst:e}");
    // What cannot be turned is refused, and the row is left as it was.
    let (x, signs) = drawn(&mut draw, 384);
    let bytes = stored(&signs);
    let (whole, short) = (SignRow::new(&bytes).unwrap(), SignRow::new(&bytes[4..]).unwrap());
    let mut row = x.clone();
    let same =
        |row: &[f32]| row.iter().zip(&x).all(|(seen, value)| seen.to_bits() == value.to_bits());
    for turn in [fold_f32, unfold_f32] {
        for (len, group) in [(384, 256), (384, 512), (383, 128), (0, 128)] {
            let signs = SignRow::new(&bytes[..4 * len]).unwrap();
            assert_eq!(
                turn(&mut row[..len], Some(signs), group),
                Err(Error::InvalidLength),
                "{len} by {group}"
            );
        }
        for group in [0, 3, 96, 192, 127, usize::MAX] {
            assert_eq!(turn(&mut row, Some(whole), group), Err(Error::InvalidShape), "{group}");
            assert_eq!(turn(&mut row, None, group), Err(Error::InvalidShape), "{group}");
        }
        assert_eq!(turn(&mut row, Some(short), 128), Err(Error::InvalidLength), "a missing sign");
        assert!(same(&row));
    }
    for (at, value) in [(0, f32::NAN), (200, f32::INFINITY), (383, f32::NEG_INFINITY)] {
        let mut row = x.clone();
        row[at] = value;
        let kept = row.clone();
        assert_eq!(fold_f32(&mut row, Some(whole), 128), Err(Error::NonFiniteInput));
        assert_eq!(unfold_f32(&mut row, None, 128), Err(Error::NonFiniteInput));
        assert!(row.iter().zip(&kept).all(|(seen, value)| seen.to_bits() == value.to_bits()));
    }
    // A stored sign is the whole number +1 or -1, on four bytes.
    for sign in [0_i32, 2, -2, 0x0101, i32::MIN, 0x0100_0001] {
        assert_eq!(SignRow::new(&stored(&[1, sign, -1])).err(), Some(Error::InvalidCode), "{sign}");
    }
    for len in [1, 2, 3, 5, 7] {
        assert_eq!(SignRow::new(&bytes[..len]).err(), Some(Error::InvalidLength), "{len}");
    }
    assert!(SignRow::new(&[]).unwrap().is_empty());
}

#[test]
fn bdd_h12_rotation_overflow() {
    let limit = bound("rotation", "scaled");
    // A sum on the way leaves the 32-bit range, where the turned value itself would fit.
    let over: [(usize, Vec<f32>); 4] = [
        (4, vec![f32::MAX, f32::MAX, 0.0, 0.0]),
        (2, vec![1.0, 2.0, f32::MAX, f32::MAX / 2.0]),
        (4096, vec![f32::MAX / 4000.0; 4096]),
        (
            8,
            vec![
                f32::MAX / 4.0,
                -f32::MAX / 4.0,
                f32::MAX / 4.0,
                -f32::MAX / 4.0,
                -f32::MAX / 4.0,
                f32::MAX / 4.0,
                -1.0,
                1.0,
            ],
        ),
    ];
    for (group, row) in over {
        for turn in [fold_f32, unfold_f32] {
            let mut turned = row.clone();
            assert_eq!(turn(&mut turned, None, group), Err(Error::NonFiniteOutput), "by {group}");
        }
    }
    // Just under that limit the values are finite, and the row keeps its norm.
    let under: [(usize, Vec<f32>); 4] = [
        (4, vec![f32::MAX / 2.0, f32::MAX / 2.0 * 0.999, 0.0, 0.0]),
        (2, vec![1.0, 2.0, f32::MAX / 2.0, f32::MAX / 2.0 * 0.999]),
        (4096, vec![f32::MAX / 4100.0; 4096]),
        (
            8,
            vec![
                f32::MAX / 8.0,
                -f32::MAX / 8.0,
                f32::MAX / 8.0,
                -f32::MAX / 8.0,
                -f32::MAX / 8.0,
                f32::MAX / 8.0,
                -1.0,
                1.0,
            ],
        ),
    ];
    for (group, row) in under {
        let bytes = stored(
            &row.iter().enumerate().map(|(at, _)| 1 - 2 * (at as i32 % 2)).collect::<Vec<_>>(),
        );
        for turn in [fold_f32, unfold_f32] {
            let mut turned = row.clone();
            turn(&mut turned, Some(SignRow::new(&bytes).unwrap()), group).unwrap();
            assert!(turned.iter().all(|value| value.is_finite()), "by {group}");
            let kept = (norm(&turned) - norm(&row)).abs() / norm(&row);
            assert!(kept <= limit, "by {group}: {kept:e}");
        }
    }
}
