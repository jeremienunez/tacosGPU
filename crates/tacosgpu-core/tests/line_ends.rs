//! A text between line ends gives the tokens of the whole, and nothing is
//! copied: every short text made of the characters that change a cut, with
//! each count of line ends before and after it, against `Tokenizer::encode`
//! on the same bytes put together. Both cuts are held.
//!
//! What llama.cpp gives for such texts inside a conversation is in
//! tests/thinking.rs.
#[path = "support/conversation_record.rs"]
#[allow(dead_code, unused_imports)]
mod support;

use support::vocabulary::directory::text;
use support::{with_tokenizer, Vocabulary, FILL};
use tacosgpu_core::{Markers, Tokenizer, TokenizerRefusal};

const THINKING: &str = include_str!("../../../fixtures/text/thinking_vocabulary.tsv");
/// A letter, a number, a point, an apostrophe and the letter of a contraction,
/// the white space of ASCII with its two line ends, then a letter of two
/// bytes, a combining mark, an ideographic space, a wide mark, the character
/// U+0085, and the long s.
const CHARACTERS: [char; 14] = [
    'a', '1', '.', '\'', 's', ' ', '\t', '\n', '\r', '\u{e9}', '\u{301}', '\u{3000}', '\u{ff01}',
    '\u{17f}',
];
/// The row of the longest text: three characters of three bytes, two line ends on each side.
const WORKING: usize = 7 * (3 * 3 + 4);

/// Every text of this many characters.
fn texts_of(length: u32) -> impl Iterator<Item = String> {
    let count = CHARACTERS.len();
    (0..count.pow(length)).map(move |mut number| {
        let mut made = String::new();
        for _ in 0..length {
            made.push(CHARACTERS[number % count]);
            number /= count;
        }
        made
    })
}

fn between(tokenizer: &Tokenizer<'_, '_>, before: usize, text: &str, after: usize) -> Vec<u32> {
    let mut tokens = [FILL; WORKING];
    let count = tokenizer.encode_between(before, text, after, &mut [FILL; WORKING], &mut tokens);
    tokens[..count.expect("rows that are long enough")].to_vec()
}

fn whole(tokenizer: &Tokenizer<'_, '_>, text: &str) -> Vec<u32> {
    let mut tokens = [FILL; WORKING];
    let count = tokenizer.encode(text, Markers::AsText, &mut [FILL; WORKING], &mut tokens);
    tokens[..count.expect("rows that are long enough")].to_vec()
}

#[test]
fn a_text_between_line_ends_has_the_tokens_of_the_whole() {
    for cut in ["qwen35", "qwen2"] {
        let mut vocabulary = Vocabulary::read(THINKING);
        vocabulary.set("tokenizer.ggml.pre", text(cut));
        if cut == "qwen2" {
            // A file of this cut has no key for a first token.
            vocabulary.remove("tokenizer.ggml.bos_token_id");
        }
        with_tokenizer(&vocabulary, |tokenizer| {
            let mut joined = 0;
            for made in (0..=3).flat_map(texts_of) {
                for (before, after) in (0..9).map(|both| (both / 3, both % 3)) {
                    let (first, last) = ("\n".repeat(before), "\n".repeat(after));
                    let wanted = whole(tokenizer, &format!("{first}{made}{last}"));
                    let found = between(tokenizer, before, &made, after);
                    assert_eq!(found, wanted, "{cut}: {before} {made:?} {after}");
                    let apart = [&first, &made, &last].map(|part| whole(tokenizer, part)).concat();
                    joined += usize::from(apart != wanted);
                }
            }
            // The texts are made so that the join is seen: cut in three, many give other tokens.
            assert!(joined > 1000, "{cut}: {joined}");
        });
    }
}

#[test]
fn the_rows_of_a_text_between_line_ends() {
    with_tokenizer(&Vocabulary::read(THINKING), |tokenizer| {
        // `Hello.` and two line ends: one piece of five bytes, then one of three.
        let write = |working: &mut [u32], tokens: &mut [u32]| {
            tokenizer.encode_between(1, "Hello.", 2, working, tokens)
        };
        assert_eq!(write(&mut [FILL; 35], &mut []), Ok(3));
        let mut tokens = [FILL; 4];
        assert_eq!((write(&mut [FILL; 35], &mut tokens), tokens), (Ok(3), [19, 281, 266, FILL]));
        let short = TokenizerRefusal::WorkingTooShort { numbers: 35 };
        assert_eq!(write(&mut [FILL; 34], &mut tokens), Err(short));
        let mut one = [FILL];
        let more = TokenizerRefusal::TokensTooShort { tokens: 3 };
        assert_eq!((write(&mut [FILL; 35], &mut one), one), (Err(more), [19]));
        // No line end and no text: nothing.
        assert_eq!(tokenizer.encode_between(0, "", 0, &mut [], &mut tokens), Ok(0));
        // A piece longer than a count is refused for its size.
        let beyond = tokenizer.encode_between(usize::MAX, ".", 1, &mut [], &mut []);
        assert_eq!(beyond, Err(TokenizerRefusal::SizeOverflow));
    });
}
