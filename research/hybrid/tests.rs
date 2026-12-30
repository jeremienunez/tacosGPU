use super::*;

fn reference(b: &[u8]) -> [u8; 32] {
    let mut planes = [0; 32];
    for i in 0..128 {
        let (byte, trit) = match i {
            0..=79 => (i % 16, i / 16),
            80..=119 => (16 + (i - 80) % 8, (i - 80) / 8),
            _ => (24 + i % 2, (i - 120) / 2),
        };
        let value = ((u32::from(b[byte]) * 3u32.pow(trit as u32)) % 256) * 3 / 256;
        if value != 1 {
            let at = if value == 2 { 0 } else { 16 };
            planes[at + i / 8] |= 1 << (i % 8);
        }
    }
    planes
}

#[test]
fn every_input_byte_and_position() {
    for j in 0..26 {
        for v in 0..=255 {
            let mut input = [0; 28];
            input[j] = v;
            input[26..].copy_from_slice(&[0x80, 0x3c]);
            let (mut output, mut scale) = ([0xff; 32], [0; 2]);
            assert!(convert(&input, &mut output, &mut scale));
            assert_eq!(output, reference(&input));
            assert_eq!(scale, [0x80, 0x3c]);
        }
    }
}

#[test]
fn multiple_blocks_and_reused_output() {
    let mut data = [0; 28 * 17];
    for (i, b) in data.iter_mut().enumerate() {
        *b = (i * 193 + 37) as u8;
    }
    for block in data.chunks_exact_mut(28) {
        block[27] = 0x42;
    }
    let mut out = [0xff; 32 * 17];
    let mut scale = [0xff; 34];
    assert!(convert(&data, &mut out, &mut scale));
    for (i, b) in data.chunks_exact(28).enumerate() {
        assert_eq!(out[32 * i..32 * i + 32], reference(b));
        assert_eq!(scale[2 * i..2 * i + 2], b[26..]);
    }
}

#[test]
fn fail_closed_for_partial_blocks_scales_and_nonfinite_data() {
    let mut b = [0; 28];
    for high in [0x7c, 0x7f, 0xfc, 0xff] {
        b[27] = high;
        assert!(!convert(&b, &mut [0; 32], &mut [0; 2]));
    }
    b[27] = 0;
    assert!(!convert(&b[..27], &mut [0; 32], &mut [0; 2]));
    assert!(!convert(&b, &mut [0; 31], &mut [0; 2]));
    assert!(!convert(&b, &mut [0; 32], &mut [0; 1]));
    assert!(!convert(&[], &mut [], &mut []));
}
