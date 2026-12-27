//! Read the gguf-py directory directly, independently of the engine's GGUF reader.
use std::collections::BTreeMap;

const MANIFEST: &str = include_str!("../../../../../fixtures/bonsai-1.7b/reference_directory.tsv");

pub type Rows = Vec<Vec<f32>>;

pub struct Tables<'a>(BTreeMap<&'static str, Tensor<'a>>);

struct Tensor<'a> {
    shape: &'static str,
    kind: &'static str,
    data: &'a [u8],
}

impl<'a> Tables<'a> {
    pub fn new(file: &'a [u8]) -> Self {
        let mut tensors = BTreeMap::new();
        for line in MANIFEST.lines().filter(|s| s.starts_with("tensor\t")) {
            let fields: Vec<_> = line.split('\t').collect();
            let start: usize = fields[4].parse().unwrap();
            let bytes: usize = fields[5].parse().unwrap();
            let data = &file[start..start.checked_add(bytes).unwrap()];
            let t = Tensor { shape: fields[3], kind: fields[2], data };
            assert!(tensors.insert(fields[1], t).is_none());
        }
        assert_eq!(tensors.len(), 310);
        Self(tensors)
    }

    pub fn gain(&self, name: &str) -> Vec<f32> {
        let t = &self.0[name];
        assert_eq!(t.kind, "F32");
        let width: usize = t.shape.parse().unwrap();
        assert_eq!(t.data.len(), width * 4);
        t.data.chunks_exact(4).map(|x| f32::from_le_bytes(x.try_into().unwrap())).collect()
    }

    fn matrix(&self, name: &str, width: usize, height: usize) -> &[u8] {
        let t = &self.0[name];
        assert_eq!(t.kind, "Q1_0");
        assert_eq!(t.shape, format!("{width}x{height}"));
        assert_eq!(t.data.len(), height * (width / 128) * 18);
        t.data
    }

    pub fn embeddings(&self, ids: &[u32]) -> Rows {
        let table = self.matrix("token_embd.weight", 2048, 151669);
        let stride = 2048 / 128 * 18;
        ids.iter()
            .map(|&id| {
                assert!(id < 151669);
                let start = id as usize * stride;
                let mut row = vec![0.; 2048];
                unpack(&table[start..start + stride], &mut row);
                row
            })
            .collect()
    }

    // Expand one entire row, then apply it to every position of the batch.
    pub fn project(&self, name: &str, inputs: &[Vec<f32>], height: usize) -> Rows {
        let width = inputs[0].len();
        let data = self.matrix(name, width, height);
        let mut weights = vec![0.; width];
        let mut out = vec![vec![0.; height]; inputs.len()];
        for (index, row) in data.chunks_exact(width / 128 * 18).enumerate() {
            unpack(row, &mut weights);
            for (dst, input) in out.iter_mut().zip(inputs) {
                dst[index] = dot(&weights, input);
            }
        }
        out
    }
}

// Q1_0 stores a little-endian binary16 scale and 128 signs, low bit first.
// A normalized half with exponent e has value (1024 + fraction) * 2^(e-25).
fn unpack(packed: &[u8], output: &mut [f32]) {
    assert_eq!(output.len() % 128, 0);
    assert_eq!(packed.len(), output.len() / 128 * 18);
    for (block, row) in packed.chunks_exact(18).zip(output.chunks_exact_mut(128)) {
        let bits = u16::from_le_bytes([block[0], block[1]]);
        let exponent = (bits >> 10) & 31;
        assert_ne!(exponent, 31);
        let mantissa = (bits & 1023) + if exponent == 0 { 0 } else { 1024 };
        let unit = 2.0_f32.powi(i32::from(exponent.max(1)) - 25);
        let scale = f32::from(mantissa) * if bits >> 15 == 0 { unit } else { -unit };
        for (i, dst) in row.iter_mut().enumerate() {
            let sign = (block[2 + i / 8] >> (i % 8)) & 1;
            *dst = [-scale, scale][sign as usize];
        }
    }
}

/// Each product rounds to F32. Only the ordered reduction uses F64.
pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| f64::from(x * y)).sum::<f64>() as f32
}

#[test]
fn separate_scales_and_low_bits_first() {
    let mut bytes = [0; 36];
    bytes[..2].copy_from_slice(&0xbe00_u16.to_le_bytes()); // -1.5
    bytes[2] = 1;
    bytes[17] = 128;
    bytes[18] = 1; // smallest positive subnormal
    let mut values = [0.; 256];
    unpack(&bytes, &mut values);
    assert_eq!((values[0], values[1], values[127]), (-1.5, 1.5, -1.5));
    assert_eq!(values[128], -2.0_f32.powi(-24));
}
