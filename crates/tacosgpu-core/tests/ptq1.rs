//! Scenarios of features/quantization.feature on PTQ1_0, GGML type 143: 128 weights among
//! -1, 0 and +1 in 28 bytes, with one binary16 scale. The expected values are written in
//! support/ternary.rs from the definition of the format, with no table of the engine.
#[path = "support/ternary.rs"]
mod ternary;

use tacosgpu_core::{Error, Ptq1Matrix, PTQ1_BYTES, PTQ1_SUMS, PTQ1_WEIGHTS};
use ternary::{bound, column, digits, encode, half, read, written, Draw, NULL, PLACES, VALUES};

/// The scale of the small hybrid models: one exponent, ten drawn bits and a drawn sign.
fn drawn_scale(draw: &mut Draw) -> u16 {
    0x2c00 | draw.below(1024) as u16 | (draw.below(2) as u16) << 15
}

fn view(rows: usize, cols: usize, bytes: &[u8]) -> Ptq1Matrix<'_> {
    Ptq1Matrix::new(rows, cols, bytes).unwrap()
}

/// The product written out: each weight by its value, in 64 bits, with what the weights weigh.
fn written_out(weights: &[f32], x: &[f32]) -> (f64, f64) {
    let products =
        weights.iter().zip(x).map(|(&weight, &value)| f64::from(weight) * f64::from(value));
    products.fold((0.0, 0.0), |(sum, size), product| (sum + product, size + product.abs()))
}

#[test]
fn bdd_q17_ternary_digits() {
    assert_eq!((PTQ1_WEIGHTS, PTQ1_BYTES, PTQ1_SUMS), (128, 28, 26 * 256));
    let mut columns: Vec<usize> =
        (0..PLACES).flat_map(|p| (0..5).filter_map(move |n| column(p, n))).collect();
    columns.sort_unstable();
    assert_eq!(columns, (0..PTQ1_WEIGHTS).collect::<Vec<_>>(), "each weight has one digit");
    let mut seen = [false; 256];
    let mut row = [7.0_f32; PTQ1_WEIGHTS];
    let decoded = |place: usize, byte: u8, scale: u16, row: &mut [f32; PTQ1_WEIGHTS]| {
        let mut block = [NULL; PTQ1_BYTES];
        block[place] = byte;
        block[PLACES..].copy_from_slice(&scale.to_le_bytes());
        view(1, PTQ1_WEIGHTS, &block).decode_row(0, row).unwrap();
    };
    for value in 0..VALUES {
        seen[usize::from(written(value))] = true;
        for place in 0..PLACES {
            for scale in [0x3800_u16, 0xc000, 0x2e66] {
                decoded(place, written(value), scale, &mut row);
                let mut expected = [0.0_f32; PTQ1_WEIGHTS];
                for (n, digit) in digits(value).into_iter().enumerate() {
                    if let Some(at) = column(place, n) {
                        expected[at] = f32::from(digit - 1) * half(scale);
                    }
                }
                assert_eq!(row, expected, "value {value} at place {place}, scale {scale:#06x}");
            }
        }
    }
    // The format writes 243 of the 256 bytes. The other 13 are read by the same rule.
    let unwritten: Vec<u8> = (0..=255).filter(|&byte| !seen[usize::from(byte)]).collect();
    assert_eq!(unwritten.len(), 13);
    for &byte in &unwritten {
        for place in 0..PLACES {
            decoded(place, byte, 0x3800, &mut row);
            for n in 0..5 {
                let Some(at) = column(place, n) else { continue };
                assert_eq!(row[at], f32::from(read(byte, n as u32) - 1) * 0.5, "{byte} at {place}");
                assert!([-0.5, 0.0, 0.5].contains(&row[at]));
            }
        }
    }
}

#[test]
fn bdd_q18_ternary_rows() {
    let scales = [[0x3800_u16, 0xc000], [0x3c00, 0x3400], [0xbc00, 0x4000]];
    let mut draw = Draw(18);
    let (mut bytes, mut weights) = (Vec::new(), Vec::new());
    for row in scales {
        for scale in row {
            let trits = draw.trits();
            bytes.extend(encode(&trits, scale));
            weights.extend(trits.iter().map(|&trit| f32::from(trit) * half(scale)));
        }
    }
    assert_eq!(Ptq1Matrix::byte_len(3, 256), Ok(168));
    let table = view(3, 256, &bytes);
    assert_eq!((table.rows(), table.cols()), (3, 256));
    assert_eq!(table.packed_bytes().as_ptr(), bytes.as_ptr(), "the bytes are borrowed");
    let x: Vec<f32> = (0..256).map(|_| draw.below(17) as f32 - 8.0).collect();
    let mut y = [0.0_f32; 3];
    table.gemv_f32(&x, &mut y).unwrap();
    let mut row = [0.0_f32; 256];
    for (r, expected) in weights.chunks_exact(256).enumerate() {
        assert_eq!(f64::from(y[r]), written_out(expected, &x).0, "row {r}: an exact sum");
        table.decode_row(r, &mut row).unwrap();
        assert_eq!(&row[..], expected, "row {r}");
        for (block, scale) in row.chunks_exact(128).zip(scales[r]) {
            assert!(
                block.iter().all(|weight| [0.0, half(scale).abs()].contains(&weight.abs())),
                "row {r}"
            );
            assert!(block.iter().any(|&weight| weight == half(scale)), "row {r}: its own scale");
        }
    }
    assert_eq!(table.decode_row(3, &mut row), Err(Error::RowOutOfRange));
    // A band of rows gives the same words as these rows in the whole table.
    for (first, rows) in [(0, 3), (1, 2), (2, 1), (0, 1)] {
        let band = table.stripe(first, rows).unwrap();
        assert_eq!(band.packed_bytes(), &bytes[first * 56..(first + rows) * 56]);
        let mut part = [9.0_f32; 3];
        band.gemv_f32(&x, &mut part[..rows]).unwrap();
        assert_eq!(part[..rows], y[first..first + rows]);
    }
    for (first, rows) in [(0, 0), (3, 1), (2, 2), (usize::MAX, 2)] {
        assert_eq!(table.stripe(first, rows).err(), Some(Error::RowOutOfRange), "{first}, {rows}");
    }
    // Two products leave the 32-bit range together, a third one brings the sum back.
    let mut trits = [0_i8; 128];
    trits[..3].copy_from_slice(&[1, 1, -1]);
    let far = encode(&trits, 0x7bff);
    let mut x = [0.0_f32; 128];
    x[..3].fill(3.0e33);
    let mut out = [0.0_f32];
    view(1, 128, &far).gemv_f32(&x, &mut out).unwrap();
    assert!(2.0 * 65504.0 * 3.0e33 > f64::from(f32::MAX));
    assert_eq!(out[0], 65504.0 * 3.0e33_f32);
}

#[test]
fn bdd_q19_ternary_refused() {
    for (rows, cols) in [(1, 127), (1, 129), (1, 0), (0, 128), (2, 64)] {
        assert_eq!(Ptq1Matrix::byte_len(rows, cols), Err(Error::InvalidShape), "{rows}, {cols}");
        assert_eq!(Ptq1Matrix::new(rows, cols, &[]).err(), Some(Error::InvalidShape));
    }
    assert_eq!(Ptq1Matrix::byte_len(usize::MAX, 128), Err(Error::SizeOverflow));
    let mut bytes = encode(&[1; 128], 0x3c00).repeat(2);
    for len in [0, 28, 55] {
        assert_eq!(
            Ptq1Matrix::new(2, 128, &bytes[..len]).err(),
            Some(Error::InvalidLength),
            "{len}"
        );
    }
    assert_eq!(Ptq1Matrix::new(1, 128, &bytes).err(), Some(Error::InvalidLength));
    for scale in [0x7c00_u16, 0xfc00, 0x7e00, 0x7c01, 0xffff] {
        bytes[54..].copy_from_slice(&scale.to_le_bytes());
        assert_eq!(
            Ptq1Matrix::new(2, 128, &bytes).err(),
            Some(Error::InvalidScale),
            "{scale:#06x}"
        );
    }
    bytes[54..].copy_from_slice(&0x3c00_u16.to_le_bytes());
    let table = view(2, 128, &bytes);
    assert_eq!(table.sums_len(), PTQ1_SUMS);
    let (x, mut y, mut sums) = ([1.0_f32; 129], [5.0_f32; 3], vec![6.0_f32; PTQ1_SUMS + 1]);
    let untouched =
        |y: &[f32], sums: &[f32]| y.iter().all(|&v| v == 5.0) && sums.iter().all(|&v| v == 6.0);
    // A row, an output or a table of sums of the wrong length: refused before any write.
    for (input, output, lent) in
        [(127, 2, 0), (129, 2, 0), (128, 1, 0), (128, 3, 0), (128, 2, 1), (128, 2, -1)]
    {
        let lent = (PTQ1_SUMS as isize + lent) as usize;
        let refused = table.gemv_sums_f32(&x[..input], &mut sums[..lent], &mut y[..output]);
        assert_eq!(refused, Err(Error::InvalidLength), "{input}, {output}, {lent}");
        if lent == PTQ1_SUMS {
            assert_eq!(table.gemv_f32(&x[..input], &mut y[..output]), Err(Error::InvalidLength));
        }
        assert!(untouched(&y, &sums));
    }
    for (at, value) in [(0, f32::INFINITY), (127, f32::NEG_INFINITY), (64, f32::NAN)] {
        let mut x = [1.0_f32; 128];
        x[at] = value;
        assert_eq!(table.gemv_f32(&x, &mut y[..2]), Err(Error::NonFiniteInput));
        assert_eq!(
            table.gemv_sums_f32(&x, &mut sums[..PTQ1_SUMS], &mut y[..2]),
            Err(Error::NonFiniteInput)
        );
        assert!(untouched(&y, &sums));
    }
    // A result that leaves the 32-bit range is signalled by both products.
    let far = encode(&[1; 128], 0x4000);
    let x = [f32::MAX / 100.0; 128];
    assert_eq!(view(1, 128, &far).gemv_f32(&x, &mut y[..1]), Err(Error::NonFiniteOutput));
    assert_eq!(
        view(1, 128, &far).gemv_sums_f32(&x, &mut sums[..PTQ1_SUMS], &mut y[..1]),
        Err(Error::NonFiniteOutput)
    );
}

#[test]
fn bdd_q20_ternary_sums() {
    let limit = bound("ternary_sums", "scaled");
    let mut draw = Draw(20);
    let mut worst = 0.0_f64;
    for (rows, blocks) in [(1, 1), (2, 3), (5, 2), (31, 1), (300, 3)] {
        let cols = blocks * PTQ1_WEIGHTS;
        let table = draw.table(rows, blocks, drawn_scale);
        let matrix = view(rows, cols, &table.bytes);
        assert_eq!(matrix.sums_len(), blocks * PTQ1_SUMS);
        let mut sums = vec![0.0_f32; matrix.sums_len()];
        let (mut ordered, mut summed) = (vec![0.0_f32; rows], vec![0.0_f32; rows]);
        // On whole numbers each word is that of the reference product.
        let x: Vec<f32> = (0..cols).map(|_| draw.below(201) as f32 - 100.0).collect();
        matrix.gemv_f32(&x, &mut ordered).unwrap();
        matrix.gemv_sums_f32(&x, &mut sums, &mut summed).unwrap();
        assert_eq!(
            summed.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            ordered.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
        );
        for (r, weights) in table.weights.chunks_exact(cols).enumerate() {
            assert_eq!(
                f64::from(ordered[r]),
                f64::from(written_out(weights, &x).0 as f32),
                "{rows} rows, row {r}"
            );
        }
        // On any numbers the gap stays under the named share of what the weights weigh.
        let x: Vec<f32> = (0..cols)
            .map(|_| {
                (draw.next() as f32 / 2.0_f32.powi(31) - 1.0)
                    * 2.0_f32.powi(draw.below(17) as i32 - 8)
            })
            .collect();
        matrix.gemv_f32(&x, &mut ordered).unwrap();
        matrix.gemv_sums_f32(&x, &mut sums, &mut summed).unwrap();
        for (r, weights) in table.weights.chunks_exact(cols).enumerate() {
            let (exact, size) = written_out(weights, &x);
            // The reference product is defined to the bit: each weight by its value in
            // 32 bits, the products added in the order of the columns in 64 bits.
            let products =
                weights.iter().zip(&x).map(|(&weight, &value)| f64::from(weight * value));
            let defined = products.sum::<f64>() as f32;
            assert_eq!(ordered[r].to_bits(), defined.to_bits(), "{rows} rows, row {r}");
            for found in [ordered[r], summed[r]] {
                worst = worst.max((f64::from(found) - exact).abs() / size);
                assert!((f64::from(found) - exact).abs() <= limit * size, "{rows} rows, row {r}");
            }
        }
    }
    assert!(worst > 0.0 && worst < limit, "{worst:e}");
    // A null scale and extreme values: the reference product takes over, and gives zero.
    let table = Draw(21).table(4, 2, |draw| (draw.below(2) as u16) << 15);
    let matrix = view(4, 256, &table.bytes);
    let x: Vec<f32> = (0..256).map(|at| if at % 3 == 0 { -f32::MAX } else { f32::MAX }).collect();
    let (mut sums, mut y) = (vec![6.0_f32; matrix.sums_len()], [1.0_f32; 4]);
    matrix.gemv_sums_f32(&x, &mut sums, &mut y).unwrap();
    assert_eq!(y, [0.0; 4]);
    assert!(sums.iter().all(|&sum| sum == 6.0), "the table of sums was not needed");
}

#[test]
fn bdd_q21_ternary_scale_edges() {
    let mut trits = [0_i8; 128];
    for (at, trit) in trits.iter_mut().enumerate() {
        *trit = (at % 3) as i8 - 1;
    }
    for magnitude in [0x0000_u16, 0x0001, 0x0200, 0x03ff, 0x0400, 0x7bff] {
        for sign in [0_u16, 0x8000] {
            let bits = magnitude | sign;
            let bytes = encode(&trits, bits);
            let kept = bytes.clone();
            let table = view(1, 128, &bytes);
            let mut row = [7.0_f32; 128];
            table.decode_row(0, &mut row).unwrap();
            let scale = half(bits);
            assert_eq!(scale.to_bits() >> 31, u32::from(sign >> 15));
            for (at, weight) in row.iter().enumerate() {
                let expected = f32::from(trits[at]) * scale;
                assert_eq!(
                    weight.to_bits() << 1,
                    expected.to_bits() << 1,
                    "{bits:#06x}, weight {at}"
                );
                if trits[at] != 0 && magnitude != 0 {
                    assert_eq!(weight.to_bits(), expected.to_bits(), "{bits:#06x}, weight {at}");
                    assert_eq!(
                        weight.to_bits() << 1,
                        scale.to_bits() << 1,
                        "the bits of the scale"
                    );
                }
            }
            assert_eq!(table.packed_bytes(), &kept[..]);
            assert_eq!(&table.packed_bytes()[PLACES..], &bits.to_le_bytes());
        }
    }
    assert_eq!(half(0x0001), 2.0_f32.powi(-24));
    assert_eq!(half(0x7bff), 65504.0);
}

#[test]
fn bdd_q22_ternary_same_verdict() {
    let limit = bound("ternary_sums", "scaled");
    let mut draw = Draw(22);
    let (mut finite, mut overflowed) = (0, 0);
    for case in 0..400 {
        let largest = [0x7bff_u16, 0x4400, 0x3c00, 0x3000, 0x0400, 0x0001][case % 6];
        let table = draw.table(3, 2, |draw| {
            (largest ^ (draw.below(2) as u16) << 1) | (draw.below(2) as u16) << 15
        });
        let matrix = view(3, 256, &table.bytes);
        // From the largest finite number down to where no product of the format can overflow.
        let top = f32::MAX / 2.0_f32.powi((case / 6 % 40) as i32);
        let x: Vec<f32> = (0..256)
            .map(|_| {
                top * (1.0 - draw.below(1000) as f32 / 4000.0)
                    * [1.0, -1.0, 0.0][draw.below(3) as usize]
            })
            .collect();
        let (mut sums, mut ordered, mut summed) =
            (vec![0.0_f32; matrix.sums_len()], [0.0_f32; 3], [0.0_f32; 3]);
        let first = matrix.gemv_f32(&x, &mut ordered);
        let second = matrix.gemv_sums_f32(&x, &mut sums, &mut summed);
        assert_eq!(first, second, "case {case}: one verdict");
        match first {
            Ok(()) => {
                finite += 1;
                for (r, weights) in table.weights.chunks_exact(256).enumerate() {
                    let size = written_out(weights, &x).1;
                    assert!(
                        ordered[r].is_finite() && summed[r].is_finite(),
                        "case {case}, row {r}"
                    );
                    let gap = (f64::from(ordered[r]) - f64::from(summed[r])).abs();
                    assert!(gap <= limit * size, "case {case}, row {r}: {gap:e} for {size:e}");
                }
            }
            Err(error) => {
                overflowed += 1;
                assert_eq!(error, Error::NonFiniteOutput, "case {case}");
            }
        }
    }
    assert!(finite > 50 && overflowed > 50, "{finite} finite, {overflowed} overflowed");
}
