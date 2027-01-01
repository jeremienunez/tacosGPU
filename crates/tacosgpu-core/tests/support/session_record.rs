//! Reads fixtures/session/small_session.tsv, which scripts/model_session.py
//! writes with no code of the crate: what the tokens of two texts must give
//! through every block of the small model, and how many values a cache holds.
//! fixtures/session/README.md describes the lines.
//!
//! The file of the small model is the one of the record of the weights:
//! `weights_record` builds it.
#[path = "block_record.rs"]
#[allow(dead_code)]
pub mod block;

pub use block::model::ModelFile;
pub use block::words::fingerprint;
pub use block::{bits, numbers, record, stated};

use block::words::row;

pub const RECORD: &str = include_str!("../../../../fixtures/session/small_session.tsv");

/// What one token of a text gives, in the record or in the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub token: u32,
    /// The fingerprint of its key in each block, the first block first.
    pub keys: Vec<u64>,
    /// The fingerprint of its value in each block.
    pub values: Vec<u64>,
    /// The fingerprint of its state after the last block.
    pub state: u64,
    /// The words of its output scores.
    pub scores: Vec<u32>,
}

/// The lines of one kind, each as its fields after the kind.
pub fn fields(kind: &str) -> Vec<Vec<&'static str>> {
    record::fields(RECORD, kind)
}

/// A fingerprint, written `name=fnv:` and 16 hexadecimal digits.
fn print(field: &str, name: &str) -> u64 {
    let digits = stated(field, name).strip_prefix("fnv:").unwrap_or_else(|| panic!("{field}"));
    assert_eq!(digits.len(), 16, "{field}");
    u64::from_str_radix(digits, 16).unwrap()
}

/// The texts of the record, each under its name.
pub fn texts() -> Vec<(&'static str, Vec<u32>)> {
    texts_in(RECORD)
}

/// The same in another record of the same lines.
pub fn texts_in(record: &'static str) -> Vec<(&'static str, Vec<u32>)> {
    let text = |line: &Vec<&'static str>| {
        let [name, tokens] = line[..] else { panic!("{line:?}") };
        (stated(name, "name"), numbers(stated(tokens, "tokens")))
    };
    record::fields(record, "text").iter().map(text).collect()
}

/// The tokens of one text, by its name.
pub fn text(name: &str) -> Vec<u32> {
    let found = texts().into_iter().find(|(theirs, _)| *theirs == name);
    found.unwrap_or_else(|| panic!("no text {name}")).1
}

/// What the record states for each token of a text: its lines must be those
/// of its tokens, in order, with one step per block and then the scores.
pub fn expected(name: &str, blocks: usize) -> Vec<Token> {
    expected_in(RECORD, name, &text(name), blocks)
}

/// The same in another record of the same lines, for the tokens of its text.
pub fn expected_in(record: &'static str, name: &str, tokens: &[u32], blocks: usize) -> Vec<Token> {
    let own = |line: &&Vec<&'static str>| stated(line[0], "text") == name;
    let (steps, scores) = (record::fields(record, "step"), record::fields(record, "scores"));
    let steps: Vec<_> = steps.iter().filter(own).collect();
    let scores: Vec<_> = scores.iter().filter(own).collect();
    assert_eq!((steps.len(), scores.len()), (tokens.len() * blocks, tokens.len()));
    let mut out = Vec::new();
    for (place, (&token, scored)) in tokens.iter().zip(scores).enumerate() {
        let here = [format!("place={place}"), format!("token={token}")];
        let [_, at, named, words] = scored[..] else { panic!("{scored:?}") };
        assert_eq!([at, named], [&here[0], &here[1]]);
        let (mut keys, mut values, mut state) = (Vec::new(), Vec::new(), 0);
        for (block, step) in steps[place * blocks..(place + 1) * blocks].iter().enumerate() {
            let [_, at, of, named, after, key, value] = step[..] else { panic!("{step:?}") };
            assert_eq!([at, of, named], [&here[0], &format!("block={block}"), &here[1]]);
            keys.push(print(key, "key"));
            values.push(print(value, "value"));
            // The state after a block that is not the last is the record's alone:
            // the engine gives the state after the last block.
            state = print(after, "state");
        }
        out.push(Token { token, keys, values, state, scores: bits(&row(words)) });
    }
    out
}
