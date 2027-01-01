//! A conversation with a small hybrid: its file, with the vocabulary of the record of thinking, and
//! a desk of the module open on it. The text of a published template is not in the repository, so
//! the file carries none, and the test names the template that the engine would have recognised.
//!
//! The test that reads this file has `file` and `support` beside it.
#![allow(dead_code)]

use super::file;
use super::support::vocabulary::directory::{integers, text, texts, u32_value};
use super::support::Vocabulary;
use super::thinking_record::VOCABULARY;
use tacosgpu_core::{ChatTemplate, Message, Role};
use tacosgpu_web::answer::{Book, Desk};
use tacosgpu_web::settings::{Backend, Settings};

/// The small hybrid, and the context that its file declares here: the longest conversation of the
/// record fits it.
pub const MODEL: &str = "a";
pub const CONTEXT: u32 = 1024;
const GIVEN: &str = "activation=int8\nactivation-group=32\ncontext=1024\nkv-format=f32\n";
/// The tokens of the small vocabulary that end a turn, a text and a thinking.
pub const TURN_END: u32 = 2;
pub const TEXT_END: u32 = 0;
pub const THINK_END: u32 = 8;

/// The file of a small hybrid with the vocabulary of the record, filled up with numbers. `named`
/// gives some of these another text.
pub fn written(named: &[(u32, &str)]) -> Vec<u8> {
    carrying(None, named)
}

/// The same file, which carries this chat template.
pub fn carrying(template: Option<&str>, named: &[(u32, &str)]) -> Vec<u8> {
    let Vocabulary { mut tokens, merges, .. } = Vocabulary::read(VOCABULARY);
    let (ordinary, count) = (1, file::small::number(MODEL, "vocabulary"));
    let recorded = tokens.len();
    tokens.extend((recorded..count).map(|token| (ordinary, token.to_string())));
    for &(token, text) in named {
        assert!(token as usize >= recorded, "{token} is of the record");
        tokens[token as usize].1 = text.to_owned();
    }
    let kinds: Vec<i32> = tokens.iter().map(|&(kind, _)| kind).collect();
    let tokens: Vec<&str> = tokens.iter().map(|(_, text)| &text[..]).collect();
    let merges: Vec<&str> = merges.iter().map(|merge| &merge[..]).collect();
    let mut directory = file::directory(MODEL);
    for (key, stored) in [
        ("qwen35.context_length", u32_value(CONTEXT)),
        (file::TOKENS, texts(&tokens)),
        ("tokenizer.ggml.token_type", integers(&kinds)),
        ("tokenizer.ggml.merges", texts(&merges)),
        (file::END, u32_value(TURN_END)),
        ("tokenizer.ggml.padding_token_id", u32_value(TEXT_END)),
        ("tokenizer.ggml.bos_token_id", u32_value(TEXT_END)),
    ] {
        directory.set(key, stored);
    }
    if let Some(template) = template {
        directory.set("tokenizer.chat_template", text(template));
    }
    file::written(MODEL, &directory)
}

/// What the module keeps of that file, as if its template were `template`.
pub fn book(bytes: Vec<u8>, template: ChatTemplate) -> &'static Book {
    let read = Book::keep(bytes).unwrap();
    assert!(read.template.is_none() && !read.thinks());
    let Book { start, gguf, ref tokenizer, family, .. } = *read;
    let tokenizer = tokenizer.clone();
    Box::leak(Box::new(Book { start, gguf, tokenizer, family, template: Some(template) }))
}

pub fn desk(book: &'static Book) -> Desk {
    let given = Settings::read(GIVEN.as_bytes(), Backend::Card).unwrap();
    Desk::open(book, &given.settle("small.gguf", book.limits()).unwrap()).unwrap()
}

/// The records of a conversation, as the page lends them: a thinking before its answer.
pub fn records(messages: &[Message<'_>]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut record = |kind: u8, text: &str| {
        bytes.push(kind);
        bytes.extend((text.len() as u32).to_le_bytes());
        bytes.extend(text.as_bytes());
    };
    for message in messages {
        if !message.thinking().is_empty() {
            record(3, message.thinking());
        }
        let roles = [Role::System, Role::User, Role::Assistant];
        let kind = roles.iter().position(|&role| role == message.role()).unwrap();
        record(kind as u8, message.text());
    }
    bytes
}
