//! The settings and the weights of the small hybrid models, drawn as
//! scripts/hybrid_small.py draws them, with no code of the crate. A tensor is found by
//! its place in the record of configuration of its model, which lists them in the
//! order of the file.
#![allow(dead_code)]

#[path = "ternary.rs"]
pub mod ternary;

const MODELS: &str = include_str!("../../../../fixtures/hybrid/models.tsv");
const A: &str = include_str!("../../../../fixtures/hybrid/configuration_a.tsv");
const B: &str = include_str!("../../../../fixtures/hybrid/configuration_b.tsv");
/// One seed per tensor, in the order of the file: never zero.
const SEED_STEP: u32 = 0x9E37_79B9;
/// The 24 bits of a draw, as a part of one.
const PART: f32 = 1.0 / 16_777_216.0;
/// The bounds of the 32-bit values of a tensor, by the end of its name.
const BOUNDS: [(&str, f32, f32); 6] = [
    ("ssm_a", -1.5, -0.0625),
    ("ssm_dt.bias", -1.0, 1.0),
    ("ssm_conv1d.weight", -0.5, 0.5),
    ("ssm_alpha.weight", -0.125, 0.125),
    ("ssm_beta.weight", -0.125, 0.125),
    ("norm.weight", 0.5, 1.5),
];

/// The bits of the scale of a block of a table: a fixed part, and a drawn one.
const SCALE_BASE: u16 = 0x2C00;
const SCALE_DRAWN: u32 = 0x03FF;

/// A setting of a model, as fixtures/hybrid/models.tsv writes it.
pub fn setting(model: &str, name: &str) -> &'static str {
    let fields = MODELS.lines().map(|line| line.split('\t').collect::<Vec<_>>());
    let mut found = fields.filter(|fields| fields[0] == model && fields.get(1) == Some(&name));
    found.next().unwrap_or_else(|| panic!("{model} {name}"))[2]
}

pub fn number(model: &str, name: &str) -> usize {
    setting(model, name).parse().unwrap()
}

/// A setting written as the eight hexadecimal digits of a 32-bit word.
pub fn word(model: &str, name: &str) -> u32 {
    u32::from_str_radix(setting(model, name), 16).unwrap()
}

/// Drawn 24-bit numbers: the xorshift32 of scripts/operator_float32.py.
pub struct Words(pub u32);

impl Words {
    pub fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 >> 8
    }

    /// `count` values from `low` to `high`, `high` apart.
    pub fn uniform(&mut self, count: usize, low: f32, high: f32) -> Vec<f32> {
        let span = high - low;
        (0..count).map(|_| low + self.next() as f32 * PART * span).collect()
    }
}

/// The place of a tensor in the file of its model, its storage and its sizes.
pub fn tensor(model: &str, name: &str) -> (usize, &'static str, Vec<usize>) {
    let record = if model == "a" { A } else { B };
    let tensors = record.lines().filter_map(|line| line.strip_prefix("tensor\t"));
    let (place, line) = tensors
        .enumerate()
        .find(|(_, line)| line.split('\t').next() == Some(name))
        .unwrap_or_else(|| panic!("{model} {name}"));
    let fields: Vec<&str> = line.split('\t').collect();
    (place, fields[1], fields[2].split('x').map(|size| size.parse().unwrap()).collect())
}

/// The seed of a tensor.
pub fn seed(model: &str, name: &str) -> u32 {
    let (place, ..) = tensor(model, name);
    match word(model, "seed").wrapping_add(SEED_STEP.wrapping_mul(place as u32 + 1)) {
        0 => SEED_STEP,
        seed => seed,
    }
}

/// The values of a 32-bit tensor, in the order of the file.
pub fn floats(model: &str, name: &str) -> Vec<f32> {
    let (_, storage, sizes) = tensor(model, name);
    assert_eq!(storage, "F32", "{name}");
    let (_, low, high) = BOUNDS.into_iter().find(|(end, ..)| name.ends_with(end)).unwrap();
    Words(seed(model, name)).uniform(sizes.iter().product(), low, high)
}

/// The bytes of a tensor as the file of its model holds them, and its sizes, the
/// input first: 32-bit values, or blocks of drawn digits each with a drawn scale.
pub fn stored(model: &str, name: &str) -> (Vec<u8>, Vec<usize>) {
    let (_, storage, sizes) = tensor(model, name);
    if storage == "F32" {
        let bytes = floats(model, name).iter().flat_map(|value| value.to_le_bytes()).collect();
        return (bytes, sizes);
    }
    let (mut draw, mut bytes) = (Words(seed(model, name)), Vec::new());
    for _ in 0..sizes.iter().product::<usize>() / ternary::WEIGHTS {
        let trits: Vec<i8> = (0..ternary::WEIGHTS).map(|_| (draw.next() % 3) as i8 - 1).collect();
        let scale = SCALE_BASE | (draw.next() & SCALE_DRAWN) as u16;
        bytes.extend(ternary::encode(&trits, scale));
    }
    (bytes, sizes)
}
