//! Compare complete output vectors on captured F32 inputs, one position per matrix.
//! Only reads the two ephemeral files produced by probe.sh after SHA verification.
#[allow(dead_code)]
mod lab;
use lab::Case;
use std::io::{Cursor, Read};
use tacosgpu_core::Q1Matrix;

fn word(f: &mut Cursor<Vec<u8>>) -> [u8; 4] {
    let mut buffer = [0; 4];
    f.read_exact(&mut buffer).unwrap();
    buffer
}
fn number(f: &mut Cursor<Vec<u8>>) -> usize {
    u32::from_le_bytes(word(f)) as usize
}
fn vector(f: &mut Cursor<Vec<u8>>, n: usize) -> Vec<f32> {
    (0..n).map(|_| f32::from_le_bytes(word(f))).collect()
}
fn best(y: &[f32]) -> usize {
    y.iter().enumerate().fold(0, |i, (j,&v)| if v > y[i] {j} else {i})
}

fn main() {
    let bytes = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut trace = Cursor::new(std::fs::read(std::env::args().nth(2).unwrap()).unwrap());
    let modes = [0, 2, 5, 7];
    let mut worst = [0f64; 4];
    let mut head = [0; 4];
    let mut elements = 0;
    for _ in 0..197 {
        let start = number(&mut trace);
        let k = number(&mut trace);
        let rows = number(&mut trace);
        assert!(matches!(k, 2048 | 6144) && matches!(rows, 1024 | 2048 | 6144 | 151669));
        let end = start + Q1Matrix::byte_len(rows, k).unwrap();
        let x = vector(&mut trace, k);
        let gold = vector(&mut trace, rows);
        let norm2: f64 = gold.iter().map(|&v| (v as f64).powi(2)).sum();
        assert!(norm2.is_finite() && norm2 > 0.0);
        let mut case = Case::new(rows, k, &bytes[start..end], x);
        let mut lut = Vec::new();
        for (j, &m) in modes.iter().enumerate() {
            case.project(m);
            if m == 5 { lut.clone_from(&case.y); }
            if m == 7 { assert_eq!(case.y, lut); }
            let err2: f64 = gold.iter().zip(&case.y)
                .map(|(&a, &b)| (a as f64 - b as f64).powi(2)).sum();
            let rel = (err2 / norm2).sqrt();
            assert!(rel.is_finite() && rel < 1e-4);
            worst[j] = worst[j].max(rel);
            if rows == 151669 { head[j] = best(&case.y); }
        }
        elements += rows;
    }
    assert_eq!(trace.position(), trace.get_ref().len() as u64);
    println!("REPLAY matrices=197 elements={elements} modes={modes:?} worst_rel_l2={worst:?} top={head:?}");
}
