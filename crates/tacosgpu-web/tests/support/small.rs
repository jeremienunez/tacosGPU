//! A small dense model that the web module can run: the weights of fixtures/weights, with a
//! vocabulary that the tokenizer reads and a table of as many tokens. The pinned file takes
//! 248 MB; this one is written in memory, and a test changes what it likes in it first.
//!
//! A token under 256 is the byte of its number, and any other is its number written in digits.
//! The last one ends a text. No merge joins them: a text is cut into its bytes.
#![allow(dead_code)]

#[path = "heard.rs"]
pub mod heard;
#[path = "paper.rs"]
pub mod paper;
#[path = "../../../tacosgpu-core/tests/support/weights_record.rs"]
mod weights;

use heard::{answer, Gave};
use paper::{published, Paper};
use tacosgpu_web::file::PIECE;
use tacosgpu_web::prompt::Input;
use tacosgpu_web::{Bonsai, Failure, Rows};
use weights::record::directory::{integers, text, texts, u32_value, value, Q1_ID};
use weights::{payload, ModelFile};

const TABLE: &str = "token_embd.weight";
const CONTEXT: &str = "qwen3.context_length";
const HEADS: &str = "qwen3.attention.head_count";
/// The tables that are as wide as all the heads of a block together.
const OF_HEADS: [&str; 2] = ["attn_q.weight", "attn_output.weight"];
/// Every byte, then enough other tokens for the model to choose among them.
const TOKENS: usize = 600;
/// The width of the model, and a block of its table: a scale on two bytes, then 128 signs.
const WIDTH: usize = 256;
const WEIGHTS: usize = 128;
const BLOCK: usize = 18;
/// One, as a block writes its scale: the tokens weigh the same, and a text changes the choice.
const SCALE: [u8; 2] = [0x00, 0x3C];
/// The types of a token in a file: one that writes a text, one that ends it.
const ORDINARY: i32 = 1;
const CONTROL: i32 = 3;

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

/// A vocabulary of `count` tokens that the tokenizer reads, as the head of this file says.
pub fn vocabulary(count: usize) -> Vec<String> {
    let token = |id: usize| u8::try_from(id).map_or(id.to_string(), |byte| letter(byte).into());
    (0..count).map(token).collect()
}

/// The model before it is written: what a test may change.
pub struct Small {
    file: ModelFile,
    tokens: Vec<String>,
    end: usize,
}

impl Small {
    pub fn new() -> Self {
        let mut file = ModelFile::small();
        file.directory.reshape(TABLE, Q1_ID, &[WIDTH as u64, TOKENS as u64]);
        let bytes = TOKENS * WIDTH / WEIGHTS * BLOCK;
        let mut table = payload(&format!("bytes:{bytes}:9e3779b9"));
        table.chunks_exact_mut(BLOCK).for_each(|block| block[..2].copy_from_slice(&SCALE));
        *file.payload(TABLE) = table;
        Self { file, tokens: vocabulary(TOKENS), end: TOKENS - 1 }
    }

    /// The same with four heads in place of six: those tables are as wide as the model, as the
    /// kernels of a card want them. They keep the start of their weights.
    pub fn square(mut self) -> Self {
        self.file.directory.set(HEADS, u32_value(4));
        let tensors = self.file.directory.tensors.iter().map(|tensor| tensor.name.clone());
        let wide = |name: &String| OF_HEADS.iter().any(|end| name.ends_with(end));
        for name in tensors.filter(wide).collect::<Vec<_>>() {
            self.file.directory.reshape(&name, Q1_ID, &[WIDTH as u64; 2]);
            self.file.payload(&name).truncate(WIDTH * WIDTH / WEIGHTS * BLOCK);
        }
        self
    }

    /// The length of context that the file declares.
    pub fn declaring(mut self, context: u32) -> Self {
        self.file.directory.set(CONTEXT, u32_value(context));
        self
    }

    /// The token that ends a text.
    pub fn ending(mut self, token: u32) -> Self {
        self.end = token as usize;
        self
    }

    /// Write `token` with these letters. A byte keeps its own: a text is made of them.
    pub fn writing(mut self, token: u32, letters: String) -> Self {
        assert!(token > u32::from(u8::MAX) && token as usize != self.end, "{token}");
        self.tokens[token as usize] = letters;
        self
    }

    /// Add pairs that no reader asks for, until the directory holds `places` entries.
    pub fn crowded(mut self, places: usize) -> Self {
        for more in self.places()..places {
            self.file.directory.set(&format!("test.more.{more}"), u32_value(more as u32));
        }
        self
    }

    /// The metadata pairs and the tensors of the file that `bytes` writes.
    pub fn places(&self) -> usize {
        self.directory().pairs.len() + self.file.directory.tensors.len()
    }

    fn directory(&self) -> weights::record::directory::Directory {
        let mut directory = self.file.directory.clone();
        let mut types = vec![ORDINARY; TOKENS];
        types[self.end] = CONTROL;
        let tokens: Vec<&str> = self.tokens.iter().map(String::as_str).collect();
        for (key, stored) in [
            ("tokenizer.ggml.model", text("gpt2")),
            ("tokenizer.ggml.pre", text("qwen2")),
            ("tokenizer.ggml.tokens", texts(&tokens)),
            ("tokenizer.ggml.token_type", integers(&types)),
            ("tokenizer.ggml.merges", texts(&[])),
            ("tokenizer.ggml.add_bos_token", value(7, &[0])),
            ("tokenizer.ggml.eos_token_id", u32_value(self.end as u32)),
        ] {
            directory.set(key, stored);
        }
        directory
    }

    pub fn bytes(&self) -> Vec<u8> {
        ModelFile { directory: self.directory(), payloads: self.file.payloads.clone() }.bytes()
    }

    /// The model as the web module admits it: by the SHA-256 of its bytes.
    pub fn admitted(&self) -> Result<Bonsai, Failure> {
        let bytes = self.bytes();
        Bonsai::admitted(&Paper::by(PIECE, &bytes), &[published(&bytes)])
    }
}

/// Ask for what follows a text, in the rows of a context.
pub fn continued(rows: &mut Rows, prompt: &str, quota: usize) -> Gave {
    answer(rows, (Input::Text, prompt.as_bytes()), quota)
}
