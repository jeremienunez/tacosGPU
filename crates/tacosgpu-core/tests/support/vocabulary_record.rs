//! Reads fixtures/tokenizer/small_vocabulary.tsv, a vocabulary written by
//! hand, or another record of the same lines, and builds the file that it
//! describes, byte for byte as scripts/vocabulary_file.py builds it. Reads
//! the records of the tokens that the reference runtime gives for fixed
//! texts. fixtures/tokenizer/README.md describes the lines.
#[path = "qwen3_directory.rs"]
#[allow(dead_code)]
pub mod directory;

use directory::{integers, text, texts, u32_value, value, Directory};
use tacosgpu_core::Markers;

pub const VOCABULARY: &str = include_str!("../../../../fixtures/tokenizer/small_vocabulary.tsv");
pub const SMALL_TOKENS: &str = include_str!("../../../../fixtures/tokenizer/small_tokens.tsv");
pub const TOKENS: &str = "tokenizer.ggml.tokens";
pub const TYPES: &str = "tokenizer.ggml.token_type";
pub const MERGES: &str = "tokenizer.ggml.merges";
/// The types of tokens that a record names, with their numbers in a file.
pub const ORDINARY: i32 = 1;
pub const CONTROL: i32 = 3;
pub const USER_DEFINED: i32 = 4;
/// A token that a hybrid file sets aside.
pub const UNUSED: i32 = 5;

/// The lines of a record that are no comment, each as its fields.
pub fn lines(record: &str) -> Vec<Vec<&str>> {
    let kept = record.lines().filter(|line| !line.starts_with('#'));
    kept.map(|line| line.split('\t').collect()).collect()
}

/// The bytes that a field gives in hexadecimal.
pub fn bytes_of(hex: &str) -> Vec<u8> {
    assert!(hex.len() % 2 == 0 && hex.is_ascii(), "{hex}");
    (0..hex.len() / 2).map(|at| u8::from_str_radix(&hex[at * 2..at * 2 + 2], 16).unwrap()).collect()
}

/// The character that stands for a byte in the text of an ordinary token.
/// The bytes that print stand for themselves; the others take the code
/// points from 0x100 on, in their order.
pub fn character(byte: u8) -> char {
    let plain = |byte: u8| matches!(byte, 0x21..=0x7E | 0xA1..=0xAC | 0xAE..=0xFF);
    let others_before = (0..byte).filter(|&other| !plain(other)).count() as u32;
    if plain(byte) {
        char::from(byte)
    } else {
        char::from_u32(0x100 + others_before).unwrap()
    }
}

/// The text that a file stores for the bytes of an ordinary token.
pub fn stored(bytes: &[u8]) -> String {
    bytes.iter().map(|&byte| character(byte)).collect()
}

/// 64 bits over some bytes: FNV-1a, as the records write it.
pub fn fingerprint(bytes: &[u8]) -> String {
    let step = |digest: u64, &byte| (digest ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    format!("fnv:{:016x}", bytes.iter().fold(0xcbf2_9ce4_8422_2325, step))
}

/// A vocabulary, as a test changes it before its file is built.
#[derive(Clone)]
pub struct Vocabulary {
    /// The pairs in the order of the file: a key with its stored value, or
    /// with none for a list that is written from the tokens and the merges.
    pub pairs: Vec<(String, Option<Vec<u8>>)>,
    /// The type and the stored text of each token.
    pub tokens: Vec<(i32, String)>,
    /// The stored text of each merge, in the order of the ranks.
    pub merges: Vec<String>,
}

impl Vocabulary {
    /// The small vocabulary of the record.
    pub fn small() -> Self {
        Self::read(VOCABULARY)
    }

    /// The vocabulary that a record describes.
    pub fn read(record: &str) -> Self {
        let mut read = Self { pairs: Vec::new(), tokens: Vec::new(), merges: Vec::new() };
        for line in lines(record) {
            match line[..] {
                ["key", name, "STRING", written] => {
                    read.pairs.push((name.into(), Some(text(written))))
                }
                ["key", name, "UINT32", written] => {
                    read.pairs.push((name.into(), Some(u32_value(written.parse().unwrap()))));
                }
                ["key", name, "BOOL", written] => {
                    read.pairs.push((name.into(), Some(value(7, &[u8::from(written == "true")]))));
                }
                ["list", name] => read.pairs.push((name.into(), None)),
                ["token", number, kind, written] => {
                    assert_eq!(number.parse(), Ok(read.tokens.len()));
                    read.tokens.push(match kind {
                        "normal" => (ORDINARY, stored(&bytes_of(written))),
                        "control" => (CONTROL, written.into()),
                        "user" => (USER_DEFINED, written.into()),
                        "unused" => (UNUSED, written.into()),
                        _ => panic!("{line:?}"),
                    });
                }
                ["merge", rank, left, right] => {
                    assert_eq!(rank.parse(), Ok(read.merges.len()));
                    read.merges.push([stored(&bytes_of(left)), stored(&bytes_of(right))].join(" "));
                }
                _ => panic!("{line:?}"),
            }
        }
        read
    }

    /// Every byte of the file: the header, then each pair. It has no tensor.
    pub fn bytes(&self) -> Vec<u8> {
        let list = |key: &str| match key {
            TOKENS => texts(&self.tokens.iter().map(|(_, text)| &text[..]).collect::<Vec<_>>()),
            TYPES => integers(&self.tokens.iter().map(|&(kind, _)| kind).collect::<Vec<_>>()),
            MERGES => texts(&self.merges.iter().map(|merge| &merge[..]).collect::<Vec<_>>()),
            _ => panic!("{key} is no list of a vocabulary"),
        };
        let stored = |(key, stored): &(String, Option<Vec<u8>>)| {
            (key.clone(), stored.clone().unwrap_or_else(|| list(key)))
        };
        Directory { pairs: self.pairs.iter().map(stored).collect(), tensors: Vec::new() }.bytes()
    }

    /// Replace the value under `key`, or add the pair after the others.
    pub fn set(&mut self, key: &str, stored: Vec<u8>) {
        match self.pairs.iter_mut().find(|(name, _)| name == key) {
            Some(pair) => pair.1 = Some(stored),
            None => self.pairs.push((key.into(), Some(stored))),
        }
    }

    pub fn remove(&mut self, key: &str) {
        let before = self.pairs.len();
        self.pairs.retain(|(name, _)| name != key);
        assert_eq!(self.pairs.len() + 1, before, "{key}");
    }

    /// Add an ordinary token after the others, and give its number.
    pub fn ordinary(&mut self, bytes: &[u8]) -> u32 {
        self.tokens.push((ORDINARY, stored(bytes)));
        self.tokens.len() as u32 - 1
    }

    /// Add a token of this type with this stored text, and give its number.
    pub fn token(&mut self, kind: i32, written: &str) -> u32 {
        self.tokens.push((kind, written.into()));
        self.tokens.len() as u32 - 1
    }

    /// Add a merge of two texts after the others, given by their bytes.
    pub fn merge(&mut self, left: &[u8], right: &[u8]) {
        self.merges.push([stored(left), stored(right)].join(" "));
    }
}

/// What the reference runtime gave for one text, read one way.
pub struct Recorded {
    pub name: &'static str,
    /// Which markers the reference runtime read as tokens.
    pub markers: Markers,
    pub text: String,
    pub tokens: Vec<u32>,
}

/// The texts of a record of tokens, each read in every way of the record,
/// in its order. The count that the record states is the count of its texts.
pub fn recorded(record: &'static str) -> Vec<Recorded> {
    let lines = lines(record);
    let read = |line: &Vec<&'static str>| {
        let ["tokens", name, way, written, count, tokens] = line[..] else { panic!("{line:?}") };
        let absent = |field: &'static str| Some(field).filter(|&field| field != "-");
        let bytes = absent(written).map(bytes_of).unwrap_or_default();
        let tokens: Vec<u32> = absent(tokens)
            .map(|tokens| tokens.split(' ').map(|token| token.parse().unwrap()).collect())
            .unwrap_or_default();
        assert_eq!(count.parse(), Ok(tokens.len()), "{name}");
        let markers = match way {
            "special" => Markers::AsTokens,
            "plain" => Markers::ControlAsText,
            "text" => Markers::AsText,
            _ => panic!("{name}: {way}"),
        };
        Recorded {
            name,
            markers,
            text: String::from_utf8(bytes).expect("a text of a record is UTF-8"),
            tokens,
        }
    };
    let texts: Vec<Recorded> = lines.iter().filter(|line| line[0] == "tokens").map(read).collect();
    let stated: Vec<_> = lines.iter().filter(|line| line[..2] == ["count", "texts"]).collect();
    assert_eq!(stated.len(), 1);
    // Each text is read with every marker as a token, then with the control
    // markers as ordinary text, then, in a record of a small vocabulary, with
    // no marker read at all.
    let ways = if lines[0][0] == "vocabulary" { 3 } else { 2 };
    assert_eq!(stated[0][2].parse(), Ok(texts.len() / ways));
    let order = [Markers::AsTokens, Markers::ControlAsText, Markers::AsText];
    for read in texts.chunks(ways) {
        let found: Vec<Markers> = read.iter().map(|way| way.markers).collect();
        assert_eq!(found, order[..ways], "{}", read[0].name);
        assert!(read.iter().all(|way| (way.name, &way.text) == (read[0].name, &read[0].text)));
    }
    texts
}
