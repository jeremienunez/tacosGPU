//! The small hybrid models with a vocabulary that the tokenizer reads: their own writes every
//! token in digits, and a text is made of bytes. The test holds `small` and `small_files` beside.
use super::small;
use super::small_files::hybrid::file;

/// The whole file of a small hybrid model.
pub fn hybrid(name: &str) -> Vec<u8> {
    let mut directory = file::directory(name);
    let tokens = small::vocabulary(file::small::number(name, "vocabulary"));
    let tokens: Vec<&str> = tokens.iter().map(String::as_str).collect();
    directory.set(file::TOKENS, file::record::directory::texts(&tokens));
    file::written(name, &directory)
}
