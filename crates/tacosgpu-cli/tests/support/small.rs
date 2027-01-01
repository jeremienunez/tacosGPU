//! The small hybrid models of fixtures/hybrid, written to files of their own, and the
//! command run on them in the process, by the function that the program calls.
//!
//! A file is admitted by a list that the test builds: its length and its SHA-256, as
//! the pinned files are admitted by the list of the program.
//!
//! The files that scripts/hybrid_small.py writes name their tokens by their numbers: no
//! tokenizer reads such a vocabulary. `readable` gives a model the smallest vocabulary
//! that one reads, and leaves every weight as it is: the tokens that the model chooses
//! are still those of its records.
#![allow(dead_code)]

#[path = "../../../tacosgpu-core/tests/support/hybrid_file.rs"]
pub mod file;

use file::record::directory::{texts, Directory};
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use tacosgpu_cli::{command, index_len, Admitted};
use tacosgpu_core::{sha256, Gguf, GgufLimits};

pub const A_FLOAT: &str = include_str!("../../../../fixtures/hybrid/a_float.tsv");
pub const A_INT8: &str = include_str!("../../../../fixtures/hybrid/a_int8.tsv");
pub const B_FLOAT: &str = include_str!("../../../../fixtures/hybrid/b_float.tsv");
pub const B_INT8: &str = include_str!("../../../../fixtures/hybrid/b_int8.tsv");
/// The exit codes of the command.
pub const DONE: u8 = 0;
pub const FAILED: u8 = 1;
pub const REFUSED: u8 = 2;
/// The trained context of both small models.
pub const CONTEXT: &str = "32";

/// What says to a test that it runs in the process of little room.
const HELD: &str = "TACOSGPU_TEST_HELD";
/// The room that the system grants to that process, in KiB: it holds a few small requests, and
/// nothing near the longest context that a file can declare.
const GRANTED: &str = "4000000";

static WRITTEN: AtomicUsize = AtomicUsize::new(0);

/// A file of a small model, removed when the test ends, and the list that admits it.
pub struct Small {
    pub path: PathBuf,
    pub list: [Admitted; 1],
}

impl Drop for Small {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// What a command gave.
#[derive(Debug, PartialEq, Eq)]
pub struct Gave {
    pub code: u8,
    pub out: String,
    pub log: String,
}

impl Gave {
    /// The first line of the diagnostic.
    pub fn reason(&self) -> &str {
        self.log.lines().next().unwrap_or_default()
    }
}

/// The first field of the only line of a kind, in a record of a small model.
pub fn stated<'a>(record: &'a str, kind: &str) -> &'a str {
    let mut lines = record.lines().filter_map(|line| line.strip_prefix(kind)?.strip_prefix('\t'));
    let line = lines.next().unwrap_or_else(|| panic!("no line {kind}"));
    assert!(lines.next().is_none(), "two lines {kind}");
    line.split('\t').next().unwrap()
}

/// The tokens of a line of a record: `text` or `generated`.
pub fn tokens(record: &str, kind: &str) -> Vec<u32> {
    stated(record, kind).split(',').map(|token| token.parse().unwrap()).collect()
}

/// What the command writes for tokens that it traces, then for its stop.
pub fn traced(tokens: &[u32], stop: &str) -> String {
    let mut log: String = tokens.iter().map(|token| format!("token {token}\n")).collect();
    log.push_str(&format!("stop {stop}\n"));
    log
}

/// The character that writes a byte in an ordinary token: docs/TOKENIZER.md.
fn letter(byte: u8) -> char {
    let point = match byte {
        0x21..=0x7E | 0xA1..=0xAC | 0xAE..=0xFF => u32::from(byte),
        0x00..=0x20 => 0x100 + u32::from(byte),
        0x7F..=0xA0 => 0x121 + u32::from(byte - 0x7F),
        0xAD => 0x143,
    };
    char::from_u32(point).expect("a character")
}

/// Give a key of a directory another value.
pub fn set(directory: &mut Directory, key: &str, stored: Vec<u8>) {
    let pair = directory.pairs.iter_mut().find(|pair| pair.0 == key);
    pair.unwrap_or_else(|| panic!("no key {key}")).1 = stored;
}

/// The directory of a small model, with a vocabulary that the tokenizer reads: a token
/// under 256 is the byte of its number, and any other is its number written in digits.
/// No merge joins them: a text is cut into its bytes.
pub fn readable(model: &str) -> Directory {
    worded(model, &[])
}

/// The same, with other letters for some of its tokens. A byte keeps its own.
pub fn worded(model: &str, others: &[(u32, &str)]) -> Directory {
    let mut directory = file::directory(model);
    let mut tokens: Vec<String> = (0..file::small::number(model, "vocabulary"))
        .map(|token| u8::try_from(token).map_or(token.to_string(), |byte| letter(byte).to_string()))
        .collect();
    for &(token, letters) in others {
        assert!(token > u32::from(u8::MAX), "{token}");
        tokens[token as usize] = letters.to_owned();
    }
    let tokens: Vec<&str> = tokens.iter().map(String::as_str).collect();
    set(&mut directory, file::TOKENS, texts(&tokens));
    directory
}

/// The text of tokens of a readable small model, as a stream of text gives it.
pub fn text_of(tokens: &[u32]) -> String {
    let mut bytes = Vec::new();
    for &token in tokens {
        match u8::try_from(token) {
            Ok(byte) => bytes.push(byte),
            Err(_) => bytes.extend(token.to_string().bytes()),
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Write bytes to a file of their own, without admitting them.
pub fn kept(name: &str, bytes: &[u8]) -> PathBuf {
    let place = WRITTEN.fetch_add(1, Ordering::Relaxed);
    let file = format!("tacosgpu-{}-{place}-{name}.gguf", std::process::id());
    let path = std::env::temp_dir().join(file);
    fs::write(&path, bytes).expect("a temporary file");
    path
}

/// Where the first tensor of a file starts: the length of its directory. Bytes
/// that no reader takes for a directory are one, whole.
pub fn directory_len(bytes: &[u8]) -> u64 {
    let mut index = vec![0; index_len(bytes).unwrap_or(0)];
    let read = Gguf::parse_directory(bytes, &GgufLimits::default(), &mut index);
    read.map_or(bytes.len(), |gguf| gguf.data_offset()) as u64
}

/// Write bytes to a file of their own, and admit them as they are.
pub fn written(name: &'static str, bytes: &[u8]) -> Small {
    let digest = Box::leak(file::hexadecimal(&sha256(bytes)).into_boxed_str());
    let (size, directory) = (bytes.len() as u64, directory_len(bytes));
    let list = [Admitted { name, size, directory, digest }];
    Small { path: kept(name, bytes), list }
}

/// A readable small model, admitted as it is written.
pub fn small(model: &'static str) -> Small {
    written(model, &file::written(model, &readable(model)))
}

/// Run the command on a file, with the options that follow `--model` and its path.
pub fn gave(path: &PathBuf, list: &[Admitted], options: &[&str], input: &str) -> Gave {
    let mut args: Vec<OsString> = vec!["--model".into(), path.into()];
    args.extend(options.iter().map(OsString::from));
    let (mut out, mut log) = (Vec::new(), Vec::new());
    let code = command(&args, list, input.as_bytes(), &mut out, &mut log);
    Gave { code, out: String::from_utf8(out).unwrap(), log: String::from_utf8(log).unwrap() }
}

/// Whether this test is in the process of little room. If not, it runs there first, alone, and
/// must pass: the caller then has nothing left to do.
///
/// A system may grant any room, and a program that writes the whole of it would take the
/// memory of the machine. In a process that is granted little, a refusal is the same
/// everywhere, and a fault costs nothing.
pub fn in_little_room(test: &str) -> bool {
    if std::env::var_os(HELD).is_some() {
        return true;
    }
    let mut shell = Command::new("sh");
    shell.args(["-c", "ulimit -v \"$0\" && exec \"$@\"", GRANTED]);
    shell.arg(std::env::current_exe().expect("this program")).args(["--exact", test]);
    let held = shell.env(HELD, "1").output().expect("a shell");
    let [said, failed] = [&held.stdout, &held.stderr].map(|text| String::from_utf8_lossy(text));
    assert!(held.status.success() && said.contains(" 1 passed"), "{said}{failed}");
    false
}
