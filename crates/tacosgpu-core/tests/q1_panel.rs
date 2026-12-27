use tacosgpu_core::{Error, Q1Matrix};

fn packed(rows: usize, blocks: usize) -> Vec<u8> {
    let mut data = vec![0; rows * blocks * 18];
    let scales: [u16; 9] = [0x3c00, 0xbc00, 0xb555, 0x3c01, 0, 0x8000, 1, 0x8001, 0x7bff];
    for (i, block) in data.chunks_exact_mut(18).enumerate() {
        block[..2].copy_from_slice(&scales[i % scales.len()].to_le_bytes());
        for (j, bits) in block[2..].iter_mut().enumerate() {
            *bits = (i * 43 + j * 7) as u8;
        }
    }
    data
}

#[test]
fn bdd_q15_panels() {
    for rows in [1, 2, 3, 4, 5, 6, 7, 8, 11, 33] {
        for blocks in [1, 2, 3, 16, 48] {
            let data = packed(rows, blocks);
            let matrix = Q1Matrix::new(rows, blocks * 128, &data).unwrap();
            let input: Vec<_> = (0..matrix.cols()).map(|i| (i as f32 - 137.5) / 17.).collect();
            let mut reference = vec![f32::NAN; rows];
            let mut actual = vec![f32::NAN; rows];
            matrix.gemv_f32(&input, &mut reference).unwrap();
            matrix.gemv_f32_panel4(&input, &mut actual).unwrap();
            for (expected, value) in reference.iter().zip(actual) {
                assert!(expected.is_finite());
                assert_eq!(expected.to_bits(), value.to_bits());
            }
        }
    }
    // Test every mask with a unique signed sum and a negative gain.
    for mask in 0..=255u8 {
        let mut byte = [0; 18];
        byte[..2].copy_from_slice(&0xc000u16.to_le_bytes());
        byte[17] = mask;
        let file = byte.repeat(4);
        let matrix = Q1Matrix::new(4, 128, &file).unwrap();
        let mut x = [0.; 128];
        x[120..].copy_from_slice(&[1., 2., 4., 8., 16., 32., 64., 128.]);
        let mut y = [0.; 4];
        matrix.gemv_f32_panel4(&x, &mut y).unwrap();
        assert_eq!(y, [510. - 4. * f32::from(mask); 4]);
    }
}

fn repeated(scale: u16, signs: u8, prefix: &[f32]) -> Result<[u32; 4], Error> {
    let mut bytes = [signs; 18];
    bytes[..2].copy_from_slice(&scale.to_le_bytes());
    let file = bytes.repeat(4);
    let matrix = Q1Matrix::new(4, 128, &file)?;
    let mut input = [0.; 128];
    input[..prefix.len()].copy_from_slice(prefix);
    let mut out = [f32::NAN; 4];
    matrix.gemv_f32_panel4(&input, &mut out)?;
    Ok(out.map(f32::to_bits))
}

#[test]
fn bdd_q16_panel_arithmetic() {
    // Reassociation would preserve the leading one. F32 accumulation
    // would lose each small term of the next case.
    let huge = (1_u64 << 60) as f32;
    assert_eq!(repeated(0x3c00, 3, &[1., huge, huge]), Ok([0; 4]));
    let mut xs = [1. / (1_u32 << 25) as f32; 16];
    xs[0] = 1.;
    assert_eq!(repeated(0x3c00, 255, &xs), Ok([0x3f800004; 4]));
    assert_eq!(repeated(1, 1, &[f32::from_bits(2 << 23)]), Ok([1; 4]));
    assert_eq!(repeated(0x3c00, 3, &[f32::MAX; 4]), Ok([0; 4]));
    assert_eq!(repeated(0x7bff, 1, &[f32::MAX]), Err(Error::NonFiniteOutput));
    assert_eq!(repeated(0x3c00, 3, &[f32::MAX; 2]), Err(Error::NonFiniteOutput));

    let data = packed(5, 1);
    let matrix = Q1Matrix::new(5, 128, &data).unwrap();
    let mut out = [42.; 5];
    assert_eq!(matrix.gemv_f32_panel4(&[1.; 127], &mut out), Err(Error::InvalidLength));
    assert_eq!(matrix.gemv_f32_panel4(&[1.; 128], &mut out[..4]), Err(Error::InvalidLength));
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut input = [1.; 128];
        input[127] = bad;
        assert_eq!(matrix.gemv_f32_panel4(&input, &mut out), Err(Error::NonFiniteInput));
    }
    assert_eq!(out, [42.; 5]);
}
