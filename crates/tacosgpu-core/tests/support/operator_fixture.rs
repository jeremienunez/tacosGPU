//! Reads fixtures/operators/row_operators.tsv, the expected results that the
//! Python oracle writes. fixtures/operators/README.md describes the lines, the
//! drawn rows and the fingerprint that this file repeats.

pub const FIXTURE: &str = include_str!("../../../../fixtures/operators/row_operators.tsv");
/// The kinds of lines of the fixture.
pub const KINDS: [&str; 8] =
    ["sqrt", "sqrt_sweep", "exp", "exp_sweep", "rms_norm", "swiglu", "softmax", "add"];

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

pub fn word(text: &str) -> u32 {
    assert_eq!(text.len(), 8, "{text}");
    u32::from_str_radix(text, 16).unwrap()
}

pub fn value(text: &str) -> f32 {
    if text == "nan" {
        f32::NAN
    } else {
        f32::from_bits(word(text))
    }
}

/// A row of values: its words, or the values that the field says to draw.
pub fn row(field: &str) -> Vec<f32> {
    match field.strip_prefix("draw:") {
        Some(drawn) => {
            let parts: Vec<&str> = drawn.split(':').collect();
            assert_eq!(parts.len(), 4, "{field}");
            draw(parts[0].parse().unwrap(), word(parts[1]), value(parts[2]), value(parts[3]))
        }
        None => field.split(',').map(value).collect(),
    }
}

/// `count` values in [low, high): xorshift32, 24 bits per value.
pub fn draw(count: usize, seed: u32, low: f32, high: f32) -> Vec<f32> {
    let span = high - low;
    let mut state = seed;
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        values.push(low + (state >> 8) as f32 * (1.0 / 16_777_216.0) * span);
    }
    values
}

fn written(value: f32) -> String {
    if value.is_nan() {
        "nan".to_string()
    } else {
        format!("{:08x}", value.to_bits())
    }
}

/// 64 bits over the words, in order: FNV-1a with one step per word.
pub fn fingerprint(values: &[f32]) -> u64 {
    values.iter().fold(0xcbf2_9ce4_8422_2325, |state, value| {
        let word = if value.is_nan() { 0x7fc0_0000 } else { value.to_bits() };
        (state ^ u64::from(word)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The computed row must be the expected one: word for word, or by its
/// fingerprint when the fixture gives one.
pub fn assert_expected(name: &str, computed: &[f32], expected: &str) {
    match expected.strip_prefix("fnv:") {
        Some(recorded) => assert_eq!(format!("{:016x}", fingerprint(computed)), recorded, "{name}"),
        None => {
            let words: Vec<String> = computed.iter().copied().map(written).collect();
            assert_eq!(words.join(","), expected, "{name}");
        }
    }
}
