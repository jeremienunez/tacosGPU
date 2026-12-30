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
    shown(|| format!("gap\t{what}\t{seen:e}"));
    seen
}

/// With `TACOSGPU_SHOW_GAPS` set, print what a comparison measured: the tests say
/// nothing otherwise. `cargo test -- --nocapture` shows the lines.
fn shown(line: impl Fn() -> String) {
    if std::env::var_os("TACOSGPU_SHOW_GAPS").is_some() {
        println!("{}", line());
    }
}

pub fn bits(values: &[f32]) -> Vec<u32> {
    values.iter().map(|value| value.to_bits()).collect()
}

/// 32-bit floats as a model file stores them: low byte first.
pub fn stored(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|value| value.to_le_bytes()).collect()
}

/// The whole steps on each side of zero of a row rounded to 8 bits.
const LEVELS: f64 = 127.0;

/// The row of one token in rows of `width` values.
pub fn row(values: &[f32], width: usize, token: usize) -> &[f32] {
    &values[width * token..][..width]
}

/// The places of the row of one token that its record lists as near ties.
pub fn row_ties(record: &str, name: &str, width: usize, token: usize) -> Vec<usize> {
    let places = ties(record, name).into_iter().filter(|place| place / width == token);
    places.map(|place| place % width).collect()
}

/// Judge a rounded row against the recorded one, as docs/HYBRID.md says a path is
/// judged: each value is the recorded one within `limit`; at a place listed as a near
/// tie, and only there, the step beside it is accepted too. A step is the largest
/// recorded magnitude of the group of `group` values, over 127. Gives how many listed
/// places took the other step, or the first place that is refused.
pub fn judged(
    found: &[f32],
    wanted: &[f32],
    near: &[usize],
    group: usize,
    limit: f64,
) -> Result<usize, String> {
    assert_eq!(found.len(), wanted.len());
    let peak = |values: &[f32]| values.iter().fold(0.0_f64, |all, x| all.max(f64::from(x.abs())));
    let allowed = limit * if peak(wanted) > 0.0 { peak(wanted) } else { 1.0 };
    let mut other = 0;
    for (place, (seen, value)) in found.iter().zip(wanted).enumerate() {
        let gap = (f64::from(*seen) - f64::from(*value)).abs();
        if seen.is_finite() && gap <= allowed {
            continue;
        }
        let step = peak(&wanted[place - place % group..][..group]) / LEVELS;
        if !(near.contains(&place) && (gap - step).abs() <= allowed) {
            return Err(format!("place {place}: {seen:e} for {value:e}, where a step is {step:e}"));
        }
        other += 1;
    }
    Ok(other)
}

/// Hold a rounded row to the recorded one, as `judged` judges it.
pub fn hold_rounded(
    what: &str,
    found: &[f32],
    wanted: &[f32],
    near: &[usize],
    group: usize,
    limit: f64,
) -> usize {
    let other =
        judged(found, wanted, near, group, limit).unwrap_or_else(|why| panic!("{what}: {why}"));
    shown(|| format!("ties\t{what}\t{} listed\t{other} took the other step", near.len()));
    other
}
