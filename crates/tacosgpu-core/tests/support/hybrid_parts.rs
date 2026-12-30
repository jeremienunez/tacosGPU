//! Reads the records that the hybrid reference writes for the operators of a block, with
//! no code of the crate: the states of a small model, what enters and leaves each
//! operator of two of its blocks, and the cases of the recurrence.
//! fixtures/hybrid/README.md describes the lines of each file.
#![allow(dead_code)]

/// For each activation rule: its label, its record of states, its record of parts.
pub const RULES: [(&str, &str, &str); 2] = [
    (
        "float",
        include_str!("../../../../fixtures/hybrid/a_float.tsv"),
        include_str!("../../../../fixtures/hybrid/parts_a_float.tsv"),
    ),
    (
        "int8/32",
        include_str!("../../../../fixtures/hybrid/a_int8.tsv"),
        include_str!("../../../../fixtures/hybrid/parts_a_int8.tsv"),
    ),
];
pub const CASES: &str = include_str!("../../../../fixtures/hybrid/recurrence_cases.tsv");
/// The hexadecimal digits of a 32-bit word.
const DIGITS: usize = 8;

/// The fields of the lines of a kind, the kind apart.
pub fn lines<'a>(record: &'a str, kind: &str) -> Vec<Vec<&'a str>> {
    let fields = record.lines().map(|line| line.split('\t').collect::<Vec<_>>());
    fields.filter(|fields| fields[0] == kind).map(|fields| fields[1..].to_vec()).collect()
}

pub fn word(text: &str) -> f32 {
    assert_eq!(text.len(), DIGITS, "{text}");
    f32::from_bits(u32::from_str_radix(text, 16).unwrap())
}

/// Values written one after the other, eight digits each.
pub fn values(text: &str) -> Vec<f32> {
    assert_eq!(text.len() % DIGITS, 0);
    (0..text.len() / DIGITS).map(|at| word(&text[DIGITS * at..DIGITS * (at + 1)])).collect()
}

fn named(record: &str, kind: &str, name: &str) -> Vec<f32> {
    let found: Vec<_> = lines(record, kind).into_iter().filter(|line| line[0] == name).collect();
    assert_eq!(found.len(), 1, "{kind} {name}");
    let row = values(found[0][2]);
    assert_eq!(row.len(), found[0][1].parse::<usize>().unwrap(), "{kind} {name}");
    row
}

/// A part of a record of parts.
pub fn part(record: &str, name: &str) -> Vec<f32> {
    named(record, "part", name)
}

/// A state of a record of states.
pub fn state(record: &str, name: &str) -> Vec<f32> {
    named(record, "state", name)
}

/// The places of a rounded part that the record lists as near ties.
pub fn ties(record: &str, name: &str) -> Vec<usize> {
    let found: Vec<_> = lines(record, "ties").into_iter().filter(|line| line[0] == name).collect();
    assert_eq!(found.len(), 1, "ties {name}");
    let places: Vec<usize> = match found[0][2] {
        "-" => Vec::new(),
        listed => listed.split(',').map(|place| place.parse().unwrap()).collect(),
    };
    assert_eq!(places.len(), found[0][1].parse::<usize>().unwrap(), "ties {name}");
    places
}

/// The field `name=value` of a line.
pub fn field<'a>(line: &[&'a str], name: &str) -> &'a str {
    let found = line.iter().find_map(|field| field.strip_prefix(name)?.strip_prefix('='));
    found.unwrap_or_else(|| panic!("{name}"))
}

/// The largest gap between two rows, by the largest magnitude of the wanted one.
pub fn gap(found: &[f32], wanted: &[f32]) -> f64 {
    assert_eq!(found.len(), wanted.len());
    let largest = wanted.iter().fold(0.0_f64, |all, value| all.max(f64::from(value.abs())));
    let scale = if largest > 0.0 { largest } else { 1.0 };
    let gaps = found.iter().zip(wanted).map(|(seen, value)| {
        assert!(seen.is_finite(), "{seen}");
        (f64::from(*seen) - f64::from(*value)).abs() / scale
    });
    gaps.fold(0.0, f64::max)
}

/// Hold a row to a wanted one within a bound; gives the gap.
pub fn hold(what: &str, found: &[f32], wanted: &[f32], limit: f64) -> f64 {
    let seen = gap(found, wanted);
    assert!(seen <= limit, "{what}: a gap of {seen:e} over {limit:e}");
    seen
}

pub fn bits(values: &[f32]) -> Vec<u32> {
    values.iter().map(|value| value.to_bits()).collect()
}

/// 32-bit floats as a model file stores them: low byte first.
pub fn stored(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|value| value.to_le_bytes()).collect()
}
