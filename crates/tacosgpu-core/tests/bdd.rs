use tacosgpu_core::{ActivationBlock, Error, Format, MemoryPlan, PackedMatrix, GROUP_SIZE};

// Given/When/Then in features/quantization.feature, IDs are stable.
#[test]
fn bdd_q01_binary_gemv() {
    // Given: two five-weight rows, different scales, padding = zero.
    let bytes = [0b0001_0101, 0b0000_1010];
    let matrix = PackedMatrix::new(Format::Binary, 2, 5, &bytes, &[0.5, 2.0]).unwrap();
    // When
    let mut output = [0.0; 2];
    matrix.gemv_f32(&[1., 2., -3., 4., 0.5], &mut output).unwrap();
    // Then
    assert_eq!(output, [-3.75, 15.0]);
}

#[test]
fn bdd_q02_ternary_gemv() {
    let matrix = PackedMatrix::new(Format::Ternary, 1, 5, &[0x61, 0], &[0.25]).unwrap();
    let mut output = [0.0];
    matrix.gemv_f32(&[2., 3., 4., -2., 7.], &mut output).unwrap();
    assert_eq!(output, [-1.0]);
}

#[test]
fn bdd_q03_signed_extremes() {
    let input = [-128, 127, -1, 0, 1];
    let mut scratch = [ActivationBlock::default(); 1];
    for (format, bytes, expected) in
        [(Format::Binary, &[0x15][..], -255.0), (Format::Ternary, &[0x61, 0][..], -127.0)]
    {
        let matrix = PackedMatrix::new(format, 1, 5, bytes, &[1.0]).unwrap();
        let mut reference = [0.0];
        let mut candidate = [0.0];
        matrix.gemv_i8_reference(&input, &[1.0], &mut reference).unwrap();
        matrix.gemv_i8_popcount(&input, &[1.0], &mut scratch, &mut candidate).unwrap();
        assert_eq!(reference, [expected]);
        assert_eq!(candidate, reference);
    }
}

#[test]
fn bdd_q04_reserved_code() {
    assert_eq!(
        PackedMatrix::new(Format::Ternary, 1, 4, &[0x03], &[1.0]).unwrap_err(),
        Error::InvalidCode,
    );
    assert_eq!(
        PackedMatrix::new(Format::Ternary, 1, 4, &[0xc0], &[1.0]).unwrap_err(),
        Error::InvalidCode,
    );
}

#[test]
fn bdd_q05_malformed_input() {
    assert_eq!(PackedMatrix::new(Format::Binary, 0, 5, &[], &[]).unwrap_err(), Error::InvalidShape);
    assert_eq!(
        PackedMatrix::new(Format::Binary, 1, 9, &[1], &[1.0]).unwrap_err(),
        Error::InvalidLength
    );
    assert_eq!(
        PackedMatrix::new(Format::Binary, 1, 5, &[0x80], &[1.0]).unwrap_err(),
        Error::InvalidPadding
    );
    for invalid in [f32::NAN, f32::INFINITY, -1.0] {
        assert_eq!(
            PackedMatrix::new(Format::Binary, 1, 1, &[1], &[invalid]).unwrap_err(),
            Error::InvalidScale
        );
    }
}

#[test]
fn bdd_q06_overflow() {
    assert_eq!(
        PackedMatrix::new(Format::Binary, usize::MAX, 32, &[], &[]).unwrap_err(),
        Error::SizeOverflow,
    );
}

#[test]
fn bdd_q07_dimension_mismatch() {
    let matrix = PackedMatrix::new(Format::Binary, 1, 4, &[3], &[1.0]).unwrap();
    let mut out = [99.0];
    assert_eq!(matrix.gemv_f32(&[1., 2.], &mut out), Err(Error::InvalidLength));
    assert_eq!(matrix.gemv_f32(&[1., 2., 3., 4.], &mut []), Err(Error::InvalidLength));
    assert_eq!(
        matrix.gemv_i8_popcount(&[1, 2, 3, 4], &[1.0], &mut [], &mut out),
        Err(Error::InvalidLength)
    );
    assert_eq!(matrix.gemv_i8_reference(&[1, 2, 3, 4], &[], &mut out), Err(Error::InvalidLength));
    assert_eq!(out, [99.0]);
}

#[test]
fn bdd_q08_nonfinite() {
    let matrix = PackedMatrix::new(Format::Binary, 1, 2, &[3], &[1.0]).unwrap();
    assert_eq!(matrix.gemv_f32(&[f32::NAN, 1.0], &mut [0.0]), Err(Error::NonFiniteInput));
    assert_eq!(matrix.gemv_f32(&[f32::MAX, f32::MAX], &mut [0.0]), Err(Error::NonFiniteOutput));
    assert_eq!(
        matrix.gemv_i8_reference(&[1, 2], &[f32::NAN], &mut [0.0]),
        Err(Error::InvalidScale)
    );
}

fn next(state: &mut u32) -> u32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    *state
}

#[test]
fn bdd_q09_scalar_popcount_equivalence() {
    // Independent logical-weight oracle: never reads packed representation.
    let mut state = 0x7d13_af36;
    for format in [Format::Binary, Format::Ternary] {
        for cols in [1_usize, 3, 7, 8, 9, 31, 32, 33, 63, 64, 65, 127] {
            for rows in [1, 3, 5] {
                let per_byte = if format == Format::Binary { 8 } else { 4 };
                let row_bytes = cols.div_ceil(per_byte);
                let groups = cols.div_ceil(GROUP_SIZE);
                let mut packed = vec![0_u8; rows * row_bytes];
                let mut logical = vec![0_i32; rows * cols];
                let mut scales = vec![0_f32; rows * groups];
                for r in 0..rows {
                    for c in 0..cols {
                        let code = if format == Format::Binary {
                            ((next(&mut state) >> 17) & 1) as u8
                        } else {
                            ((next(&mut state) >> 16) % 3) as u8
                        };
                        logical[r * cols + c] = match format {
                            Format::Binary => 2 * i32::from(code) - 1,
                            Format::Ternary => match code {
                                1 => 1,
                                2 => -1,
                                _ => 0,
                            },
                        };
                        packed[r * row_bytes + c / per_byte] |=
                            code << ((c % per_byte) * (8 / per_byte));
                    }
                }
                for v in &mut scales {
                    *v = (next(&mut state) % 9) as f32 * 0.125;
                }
                let input: Vec<i8> =
                    (0..cols).map(|_| (next(&mut state) >> 24) as u8 as i8).collect();
                let a_scales: Vec<f32> =
                    (0..groups).map(|_| (next(&mut state) % 5) as f32 * 0.25).collect();
                let matrix = PackedMatrix::new(format, rows, cols, &packed, &scales).unwrap();
                let mut oracle = vec![0.0; rows];
                for r in 0..rows {
                    for g in 0..groups {
                        let lo = g * GROUP_SIZE;
                        let hi = (lo + GROUP_SIZE).min(cols);
                        let dot: i32 =
                            (lo..hi).map(|c| logical[r * cols + c] * i32::from(input[c])).sum();
                        oracle[r] += (dot as f32 * scales[r * groups + g]) * a_scales[g];
                    }
                }
                let mut reference = vec![0.0; rows];
                let mut candidate = vec![0.0; rows];
                let mut scratch = vec![ActivationBlock::default(); groups];
                matrix.gemv_i8_reference(&input, &a_scales, &mut reference).unwrap();
                matrix.gemv_i8_popcount(&input, &a_scales, &mut scratch, &mut candidate).unwrap();
                assert_eq!(reference, oracle, "{format:?}, {rows}x{cols}");
                assert_eq!(candidate, oracle, "{format:?}, {rows}x{cols}");
            }
        }
    }
}

#[test]
fn bdd_q10_reuse_workspace() {
    let matrix = PackedMatrix::new(Format::Binary, 1, 5, &[0x15], &[1.0]).unwrap();
    let mut scratch = [ActivationBlock::default(); 1];
    let mut output = [0.0];
    for (input, expected) in [([1, 2, 3, 4, 5], 3.0), ([0; 5], 0.0), ([-128; 5], -128.0)] {
        matrix.gemv_i8_popcount(&input, &[1.0], &mut scratch, &mut output).unwrap();
        assert_eq!(output, [expected]);
    }
}

// Given/When/Then en features/memory.feature.
#[test]
fn bdd_m01_exact_budget() {
    let plan = MemoryPlan {
        weights: 300,
        scales: 20,
        tokenizer: 10,
        scratch: 100,
        logits: 20,
        kv_cache: 200,
        recurrent_state: 30,
        staging: 50,
        margin: 70,
    };
    assert_eq!(plan.total_bytes(), Ok(800));
    assert_eq!(plan.admit(800), Ok(800));
}

#[test]
fn bdd_m02_budget_rejected() {
    let plan = MemoryPlan { weights: 300, scratch: 100, margin: 100, ..MemoryPlan::default() };
    assert_eq!(plan.admit(499), Err(Error::InsufficientMemory { required: 500, budget: 499 }));
}

#[test]
fn bdd_m03_size_overflow() {
    let plan = MemoryPlan { weights: usize::MAX, margin: 1, ..MemoryPlan::default() };
    assert_eq!(plan.total_bytes(), Err(Error::SizeOverflow));
    assert_eq!(plan.admit(usize::MAX), Err(Error::SizeOverflow));
}

use tacosgpu_core::{Q1Matrix, Q1_BYTES, Q1_WEIGHTS};

#[test]
fn bdd_q11_q1_block_layout() {
    let mut data = [0_u8; 18];
    data[..2].copy_from_slice(&[0x00, 0x38]);
    data[2] = 0x81;
    data[3] = 0x01;
    data[17] = 0x80;
    let matrix = Q1Matrix::new(1, 128, &data).unwrap();
    let mut weights = [0.0; 128];
    matrix.decode_row(0, &mut weights).unwrap();
    for (i, &value) in weights.iter().enumerate() {
        let expected = if [0, 7, 8, 127].contains(&i) { 0.5 } else { -0.5 };
        assert_eq!(value, expected, "weight {i}");
    }
    let mut y = [0.0];
    matrix.gemv_f32(&[1.0; 128], &mut y).unwrap();
    assert_eq!(y, [-60.0]);
    let mut one_hot = [0.0; 128];
    for i in 0..128 {
        one_hot[i] = 1.0;
        matrix.gemv_f32(&one_hot, &mut y).unwrap();
        assert_eq!(y[0], weights[i], "projection {i}");
        one_hot[i] = 0.0;
    }
}

#[test]
fn bdd_q12_q1_rows_and_scales() {
    let mut data = Vec::new();
    for (scale, bits) in [(0x3800_u16, 255_u8), (0x4000, 0), (0x3c00, 0), (0x3400, 255)] {
        data.extend_from_slice(&scale.to_le_bytes());
        data.extend_from_slice(&[bits; 16]);
    }
    assert_eq!(Q1Matrix::byte_len(2, 256), Ok(72));
    let matrix = Q1Matrix::new(2, 256, &data).unwrap();
    let mut y = [0.0; 2];
    matrix.gemv_f32(&[1.0; 256], &mut y).unwrap();
    assert_eq!(y, [-192.0, -96.0]);
    let mut out = [0.0; 256];
    matrix.decode_row(1, &mut out).unwrap();
    assert_eq!(&out[..128], &[-1.0; 128]);
    assert_eq!(&out[128..], &[0.25; 128]);
}

#[test]
fn bdd_q13_q1_invalid_payload() {
    assert_eq!(Q1Matrix::byte_len(1, 127), Err(Error::InvalidShape));
    assert_eq!(Q1Matrix::byte_len(0, 128), Err(Error::InvalidShape));
    assert_eq!(Q1Matrix::byte_len(usize::MAX, 128), Err(Error::SizeOverflow));
    for len in [0, 1, 17, 19] {
        assert_eq!(Q1Matrix::new(1, 128, &vec![0; len]).unwrap_err(), Error::InvalidLength);
    }
    for bad in [0x7c00_u16, 0xfc00, 0x7e00] {
        let mut bytes = [0; 36];
        bytes[18..20].copy_from_slice(&bad.to_le_bytes());
        assert_eq!(Q1Matrix::new(1, 256, &bytes).unwrap_err(), Error::InvalidScale);
    }
    let matrix = Q1Matrix::new(1, 128, &[0; 18]).unwrap();
    let mut out = [99.0; 128];
    assert_eq!(matrix.decode_row(1, &mut out), Err(Error::RowOutOfRange));
    assert_eq!(out, [99.0; 128]);
    assert_eq!(matrix.gemv_f32(&[0.0; 127], &mut [0.0]), Err(Error::InvalidLength));
    assert_eq!(matrix.gemv_f32(&[f32::NAN; 128], &mut [0.0]), Err(Error::NonFiniteInput));
}

#[test]
fn bdd_q14_q1_half_edges() {
    for (half, expected) in [
        (0x0000_u16, 0x0000_0000_u32),
        (0x8000, 0x8000_0000),
        (0x0001, 0x3380_0000),
        (0x03ff, 0x387f_c000),
        (0x0400, 0x3880_0000),
        (0x7bff, 0x477f_e000),
        (0xfbff, 0xc77f_e000),
        (0xbc00, 0xbf80_0000),
    ] {
        let mut bytes = [0xff; Q1_BYTES];
        bytes[..2].copy_from_slice(&half.to_le_bytes());
        let matrix = Q1Matrix::new(1, Q1_WEIGHTS, &bytes).unwrap();
        let mut out = [0.0; Q1_WEIGHTS];
        matrix.decode_row(0, &mut out).unwrap();
        assert_eq!(out[0].to_bits(), expected, "scale {half:#06x}");
    }
}
