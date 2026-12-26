//! The keys of the `tokenizer.` family that are read, each with its type and
//! its accepted value, and the refusal of a key that is not read.
use super::refusal::TokenizerRefusal;
use crate::{Gguf, GgufArray, GgufType, GgufValue};

const MODEL: &str = "tokenizer.ggml.model";
const PRE: &str = "tokenizer.ggml.pre";
const TOKENS: &str = "tokenizer.ggml.tokens";
const TYPES: &str = "tokenizer.ggml.token_type";
const MERGES: &str = "tokenizer.ggml.merges";
const END: &str = "tokenizer.ggml.eos_token_id";
const ADD_FIRST: &str = "tokenizer.ggml.add_bos_token";
/// The only kind of vocabulary and the only cut into pieces that are read.
const BYTE_PAIRS: &str = "gpt2";
const QWEN2: &str = "qwen2";

/// A key of this family that is not in the two lists changes what the
/// reference runtime does with a text, or may: the engine cannot tell.
const FAMILY: &str = "tokenizer.";
const READ: [&str; 7] = [MODEL, PRE, TOKENS, TYPES, MERGES, END, ADD_FIRST];
/// The template belongs to its own reader, and a batch of one never pads.
const LET_THROUGH: [&str; 2] = ["tokenizer.chat_template", "tokenizer.ggml.padding_token_id"];

/// The three lists of a vocabulary, left in the file, and its end token.
pub(super) struct Stored<'a> {
    pub(super) tokens: GgufArray<'a>,
    pub(super) types: &'a [u8],
    pub(super) merges: GgufArray<'a>,
    pub(super) end: u32,
}

/// Every key must be present, with the one accepted type and an accepted
/// value: the defaults that llama.cpp applies to absent keys are not
/// reproduced. No text of a list is read here.
pub(super) fn read<'a>(gguf: &Gguf<'a, '_>) -> Result<Stored<'a>, TokenizerRefusal> {
    let unread =
        |key: &str| key.starts_with(FAMILY) && !READ.contains(&key) && !LET_THROUGH.contains(&key);
    if let Some(pair) = gguf.first_pair_where(unread) {
        return Err(TokenizerRefusal::UnknownKey { pair });
    }
    word(gguf, MODEL, BYTE_PAIRS)?;
    word(gguf, PRE, QWEN2)?;
    let tokens = list(gguf, TOKENS, GgufType::String)?;
    let types = list(gguf, TYPES, GgufType::I32)?;
    if types.len() != tokens.len() {
        return Err(TokenizerRefusal::InvalidKey(TYPES));
    }
    let merges = list(gguf, MERGES, GgufType::String)?;
    let end = match gguf.metadata(END) {
        None => return Err(TokenizerRefusal::MissingKey(END)),
        Some(GgufValue::U32(end)) if usize::try_from(end).is_ok_and(|end| end < tokens.len()) => {
            end
        }
        Some(_) => return Err(TokenizerRefusal::InvalidKey(END)),
    };
    match gguf.metadata(ADD_FIRST) {
        None => return Err(TokenizerRefusal::MissingKey(ADD_FIRST)),
        Some(GgufValue::Bool(false)) => {}
        Some(_) => return Err(TokenizerRefusal::InvalidKey(ADD_FIRST)),
    }
    Ok(Stored { tokens, types: types.payload(), merges, end })
}

fn word(gguf: &Gguf<'_, '_>, key: &'static str, accepted: &str) -> Result<(), TokenizerRefusal> {
    match gguf.metadata(key) {
        None => Err(TokenizerRefusal::MissingKey(key)),
        Some(GgufValue::String(found)) if found == accepted => Ok(()),
        Some(_) => Err(TokenizerRefusal::InvalidKey(key)),
    }
}

fn list<'a>(
    gguf: &Gguf<'a, '_>,
    key: &'static str,
    element: GgufType,
) -> Result<GgufArray<'a>, TokenizerRefusal> {
    match gguf.metadata(key) {
        None => Err(TokenizerRefusal::MissingKey(key)),
        Some(GgufValue::Array(found)) if found.element_type() == element => Ok(found),
        Some(_) => Err(TokenizerRefusal::InvalidKey(key)),
    }
}
