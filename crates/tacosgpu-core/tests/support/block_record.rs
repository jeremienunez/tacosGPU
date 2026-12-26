//! Reads fixtures/block/small_block.tsv, which scripts/model_block.py writes
//! with no code of the crate: what the products of the tables, the steps of
//! three tokens through the blocks and their output scores must give.
//! fixtures/block/README.md describes the lines.
//!
//! The file of the small model is the one of the record of the weights:
//! `weights_record` builds it.
#[path = "weights_record.rs"]
#[allow(dead_code)]
pub mod model;

pub use model::record;
pub use model::words;

pub const RECORD: &str = include_str!("../../../../fixtures/block/small_block.tsv");

/// The lines of one kind, each as its fields after the kind.
pub fn fields(kind: &str) -> Vec<Vec<&'static str>> {
    record::fields(RECORD, kind)
}

/// The lines of one kind, whole, in the order of the record.
pub fn recorded(kind: &str) -> Vec<&'static str> {
    RECORD.lines().filter(|line| line.split('\t').next() == Some(kind)).collect()
}

/// What a field written `name=value` states.
pub fn stated<'a>(field: &'a str, name: &str) -> &'a str {
    let value = field.strip_prefix(name).and_then(|rest| rest.strip_prefix('='));
    value.unwrap_or_else(|| panic!("{field}: no {name}"))
}

/// Whole numbers separated by commas.
pub fn numbers(list: &str) -> Vec<u32> {
    list.split(',').map(|number| number.parse().unwrap()).collect()
}

/// The tokens of the text of the record, each with its position.
pub fn text() -> Vec<(u32, u32)> {
    let lines = fields("text");
    let [[tokens, positions]] = [&lines[0][..]].map(|line| [line[0], line[1]]);
    assert_eq!(lines.len(), 1);
    let (tokens, positions) =
        (numbers(stated(tokens, "tokens")), numbers(stated(positions, "positions")));
    assert_eq!(tokens.len(), positions.len());
    tokens.into_iter().zip(positions).collect()
}

/// The bytes of a table of rows of 128 weights, each weight of a row the
/// half-float that is given for it.
pub fn rows_of(scales: &[u16]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for scale in scales {
        bytes.extend_from_slice(&scale.to_le_bytes());
        bytes.extend_from_slice(&[0xff; 16]);
    }
    bytes
}

/// The words of some values: two rows are the same when their words are.
pub fn bits(values: &[f32]) -> Vec<u32> {
    values.iter().map(|value| value.to_bits()).collect()
}
