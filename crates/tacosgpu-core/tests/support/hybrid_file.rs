//! The whole file of a small hybrid model, byte for byte as scripts/hybrid_small.py
//! writes it, with no code of the crate: the directory that its record of configuration
//! describes, the keys that the record leaves out, then the payload of each tensor at a
//! multiple of 32 bytes. The record gives the size and the SHA-256 that the file must have.
#![allow(dead_code)]

#[path = "hybrid_record.rs"]
#[allow(dead_code)]
pub mod record;
#[path = "hybrid_small.rs"]
pub mod small;

use record::directory::{integers, text, texts, u32_value, Directory};
use std::ops::Range;

/// The payloads start, and each one ends, at a multiple of this many bytes.
const ALIGNMENT: usize = 32;
pub const TOKENS: &str = "tokenizer.ggml.tokens";
pub const END: &str = "tokenizer.ggml.eos_token_id";
/// The type of every token of a small vocabulary: a normal one.
const NORMAL: i32 = 1;
/// The identifier of the ternary tables, which is also the type of the file.
const TERNARY: u32 = record::directory::PTQ1_ID;

/// The record of configuration of a small model.
pub fn configuration(model: &str) -> &'static str {
    match model {
        "a" => record::A,
        "b" => record::B,
        other => panic!("no small model {other}"),
    }
}

/// The directory of a small model, with every key of its file in the order of the file.
/// Its tokens are the numbers of the vocabulary, written in digits.
pub fn directory(model: &str) -> Directory {
    let mut directory = record::directory(configuration(model));
    let end = small::number(model, "end_of_text") as u32;
    let tokens: Vec<String> =
        (0..small::number(model, "vocabulary")).map(|token| token.to_string()).collect();
    let tokens: Vec<&str> = tokens.iter().map(String::as_str).collect();
    directory.pairs.insert(1, ("general.name".into(), text(&format!("hybrid-small-{model}"))));
    let last = directory.pairs.pop().expect("a record ends with the count of its tokens");
    assert_eq!(last.0, TOKENS);
    let own = |end: &str, stored: Vec<u8>| (format!("tokenizer.ggml.{end}"), stored);
    directory.pairs.extend([
        own("model", text("gpt2")),
        own("pre", text("qwen35")),
        own("tokens", texts(&tokens)),
        own("token_type", integers(&vec![NORMAL; tokens.len()])),
        own("merges", texts(&[])),
        own("eos_token_id", u32_value(end)),
        own("padding_token_id", u32_value(end)),
        own("bos_token_id", u32_value(end)),
        own("add_bos_token", record::truth(false)),
        ("general.quantization_version".into(), u32_value(2)),
        ("general.file_type".into(), u32_value(TERNARY)),
    ]);
    directory
}

/// The file of a directory of a small model: the payloads are those of the model.
pub fn written(model: &str, directory: &Directory) -> Vec<u8> {
    laid(model, directory).0
}

/// The same file, and where it holds the payload of each tensor, in the order of the file.
pub fn laid(model: &str, directory: &Directory) -> (Vec<u8>, Vec<(String, Range<usize>)>) {
    let mut file = directory.bytes();
    file.resize(file.len().next_multiple_of(ALIGNMENT), 0);
    let mut places = Vec::new();
    for tensor in &directory.tensors {
        let start = file.len();
        file.extend(small::stored(model, &tensor.name).0);
        places.push((tensor.name.clone(), start..file.len()));
        file.resize(file.len().next_multiple_of(ALIGNMENT), 0);
    }
    (file, places)
}

/// The file of a small model, as scripts/hybrid_small.py writes it.
pub fn file(model: &str) -> Vec<u8> {
    written(model, &directory(model))
}

/// The size and the SHA-256 that the record gives for the file of a small model.
pub fn recorded(model: &str) -> (usize, &'static str) {
    let line = record::fields(configuration(model), "file");
    (line[0][1].parse().unwrap(), line[0][2])
}

/// Sixteen bytes and more, written in hexadecimal digits.
pub fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
