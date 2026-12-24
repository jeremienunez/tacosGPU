//! Reads fixtures/positions/rotary_positions.tsv, the expected results that
//! the Python oracle writes for the embedding lookup and the rotary positions.
//! fixtures/positions/README.md describes the lines and the drawn bytes that
//! this file repeats. Words, rows and fingerprints are read with
//! `operator_fixture`.
use tacosgpu_core::{RotaryPositions, RotaryScaling};

pub const FIXTURE: &str = include_str!("../../../../fixtures/positions/rotary_positions.tsv");
/// The kinds of lines of the fixture.
pub const KINDS: [&str; 11] = [
    "ln",
    "ln_sweep",
    "sin",
    "sin_sweep",
    "cos",
    "cos_sweep",
    "table",
    "pairs",
    "rotate",
    "rotate_with",
    "embedding",
];

/// Every line of results, as its tab-separated fields.
pub fn all_lines() -> Vec<Vec<&'static str>> {
    FIXTURE
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('\t').collect())
        .collect()
}

/// The lines of one kind, each as its fields after the kind.
pub fn lines(kind: &str) -> Vec<Vec<&'static str>> {
    all_lines().into_iter().filter(|fields| fields[0] == kind).map(|f| f[1..].to_vec()).collect()
}

fn word(text: &str) -> u32 {
    assert_eq!(text.len(), 8, "{text}");
    u32::from_str_radix(text, 16).unwrap()
}

/// The extension that a field names: `none`, or `yarn:<factor>:<context>`.
pub fn scaling(field: &str) -> RotaryScaling {
    let parts: Vec<&str> = field.split(':').collect();
    match parts.as_slice() {
        ["none"] => RotaryScaling::None,
        ["yarn", factor, context] => RotaryScaling::Yarn {
            factor: f32::from_bits(word(factor)),
            original_context: context.parse().unwrap(),
        },
        _ => panic!("{field}"),
    }
}

/// The plan that three fields describe: head, frequency base, extension.
pub fn plan(fields: &[&str]) -> RotaryPositions {
    let base = f32::from_bits(word(fields[1]));
    RotaryPositions::new(fields[0].parse().unwrap(), base, scaling(fields[2])).unwrap()
}

/// The table of one position, in a row of its own.
pub fn table(plan: &RotaryPositions, position: u32) -> Vec<f32> {
    let mut table = vec![0.0; plan.head()];
    plan.write_table(position, &mut table).unwrap();
    table
}

/// `count` bytes of a 1-bit table: xorshift32, one byte per step; the second
/// byte of each block of 18 loses a bit, so that no scale is infinite or NaN.
pub fn drawn_bytes(count: usize, seed: u32) -> Vec<u8> {
    let mut state = seed;
    (0..count)
        .map(|index| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state >> 8) as u8 & if index % 18 == 1 { 0xbf } else { 0xff }
        })
        .collect()
}

/// The bytes of a table: `hex:` and its bytes, or `bytes:<count>:<seed>`.
pub fn payload(field: &str) -> Vec<u8> {
    if let Some(hex) = field.strip_prefix("hex:") {
        return (0..hex.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
            .collect();
    }
    let parts: Vec<&str> = field.strip_prefix("bytes:").expect(field).split(':').collect();
    assert_eq!(parts.len(), 2, "{field}");
    drawn_bytes(parts[0].parse().unwrap(), word(parts[1]))
}
