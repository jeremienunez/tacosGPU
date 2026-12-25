//! Reads fixtures/attention/grouped_attention.tsv, the expected results that
//! the Python oracle writes for the grouped-query attention.
//! fixtures/attention/README.md describes the lines. Words, rows and
//! fingerprints are read with `operator_fixture`.
use tacosgpu_core::GroupedAttention;

pub const FIXTURE: &str = include_str!("../../../../fixtures/attention/grouped_attention.tsv");
/// The kinds of lines of the fixture.
pub const KINDS: [&str; 4] = ["scale", "shares", "attend", "chain"];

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

/// The shape that three fields describe: heads of queries, heads of keys and
/// values, values in a head.
pub fn shape(fields: &[&str]) -> GroupedAttention {
    let count = |field: &str| field.parse::<usize>().unwrap();
    GroupedAttention::new(count(fields[0]), count(fields[1]), count(fields[2])).unwrap()
}

/// The shares of one head, in a row of their own.
pub fn shares(shape: &GroupedAttention, head: usize, queries: &[f32], keys: &[f32]) -> Vec<f32> {
    let mut shares = vec![f32::NAN; keys.len() / shape.key_len()];
    shape.write_shares(head, queries, keys, &mut shares).unwrap();
    shares
}

/// The result of the attention and the shares that it leaves, in rows of
/// their own.
pub fn attend(
    shape: &GroupedAttention,
    queries: &[f32],
    keys: &[f32],
    values: &[f32],
) -> (Vec<f32>, Vec<f32>) {
    let mut shares = vec![f32::NAN; keys.len() / shape.key_len()];
    let mut output = vec![f32::NAN; shape.query_len()];
    shape.attend(queries, keys, values, &mut shares, &mut output).unwrap();
    (output, shares)
}
