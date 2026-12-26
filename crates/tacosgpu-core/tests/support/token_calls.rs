//! The calls that the tests of the tokenizer make: the tokens of a text, the
//! bytes of a token, and the texts of a record for which the engine does not
//! give the tokens of the reference runtime.
use crate::support::Recorded;
use tacosgpu_core::{Markers, Tokenizer};

/// What a row holds before a call: no call may count on it, and it is no token.
pub const FILL: u32 = 0xA5A5_A5A5;

/// The tokens of a text: counted with no row, then written in a row of
/// that length. The working row serves any text of this many bytes.
pub fn tokens_of(tokenizer: &Tokenizer<'_, '_>, text: &str, markers: Markers) -> Vec<u32> {
    let mut working = vec![FILL; Tokenizer::working_len(text.len()).unwrap()];
    let count = tokenizer.encode(text, markers, &mut working, &mut []).expect("a count");
    let mut tokens = vec![FILL; count];
    assert_eq!(tokenizer.encode(text, markers, &mut working, &mut tokens), Ok(count), "{text:?}");
    tokens
}

/// The bytes of a token: counted with no row, then written in a row of
/// that length.
pub fn bytes_of_token(tokenizer: &Tokenizer<'_, '_>, token: u32) -> Vec<u8> {
    let count = tokenizer.token_bytes(token, &mut []).expect("a count");
    let mut bytes = vec![0xA5; count];
    assert_eq!(tokenizer.token_bytes(token, &mut bytes), Ok(count), "token {token}");
    bytes
}

/// The bytes of some tokens, end to end.
pub fn bytes_of_tokens(tokenizer: &Tokenizer<'_, '_>, tokens: &[u32]) -> Vec<u8> {
    tokens.iter().flat_map(|&token| bytes_of_token(tokenizer, token)).collect()
}

/// The recorded texts for which the engine gives other tokens than the
/// reference runtime, each with what both gave.
pub fn differing(tokenizer: &Tokenizer<'_, '_>, texts: &[Recorded]) -> Vec<String> {
    let found = |recorded: &Recorded| tokens_of(tokenizer, &recorded.text, recorded.markers);
    let shown = |recorded: &Recorded| {
        let (found, way) = (found(recorded), recorded.markers);
        format!("{} {way:?}: {found:?}, not {:?}", recorded.name, recorded.tokens)
    };
    texts.iter().filter(|recorded| found(recorded) != recorded.tokens).map(shown).collect()
}

/// The recorded texts that the bytes of their tokens, end to end, do not
/// give back.
pub fn not_found_again(tokenizer: &Tokenizer<'_, '_>, texts: &[Recorded]) -> Vec<&'static str> {
    let lost = |recorded: &&Recorded| {
        let tokens = tokens_of(tokenizer, &recorded.text, recorded.markers);
        bytes_of_tokens(tokenizer, &tokens) != recorded.text.as_bytes()
    };
    texts.iter().filter(lost).map(|recorded| recorded.name).collect()
}
