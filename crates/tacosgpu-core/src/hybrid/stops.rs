//! The tokens that end a generation, resolved once from the file.
use crate::gguf::{GgufType, GgufValue};
use crate::{Gguf, ModelRefusal};

const END: &str = "tokenizer.ggml.eos_token_id";
const TOKENS: &str = "tokenizer.ggml.tokens";
/// The names under which the vocabulary of this family holds a token at which
/// the reference runtime ends a generation, whatever the file names as its
/// end of text. docs/HYBRID.md says where the list comes from and how it is
/// held to that runtime.
const NAMES: [&str; 5] =
    ["<|endoftext|>", "<|im_end|>", "<|fim_pad|>", "<|repo_name|>", "<|file_sep|>"];
/// The token that the file names, and one for each name.
const MOST: usize = NAMES.len() + 1;

/// The tokens at which a generation ends without giving them: the end of
/// text that the file names, and the tokens of its vocabulary that carry one
/// of the names of the family. They are kept in rising order, each once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StopTokens {
    tokens: [u32; MOST],
    count: usize,
}

impl StopTokens {
    /// Read the list in the directory of a file.
    ///
    /// Refused: no end of text or no list of tokens (`MissingKey`), an end of
    /// text that is not a 32-bit count or not a token of the vocabulary, a
    /// list that is not one of texts or that ends before its count
    /// (`InvalidKey`). A name that two tokens carry gives the last of them,
    /// as the reference runtime does.
    pub fn read(gguf: &Gguf<'_, '_>) -> Result<Self, ModelRefusal> {
        let tokens = match gguf.metadata(TOKENS) {
            None => return Err(ModelRefusal::MissingKey(TOKENS)),
            Some(GgufValue::Array(list)) if list.element_type() == GgufType::String => list,
            Some(_) => return Err(ModelRefusal::InvalidKey(TOKENS)),
        };
        let end = match gguf.metadata(END) {
            None => return Err(ModelRefusal::MissingKey(END)),
            Some(GgufValue::U32(end))
                if usize::try_from(end).is_ok_and(|end| end < tokens.len()) =>
            {
                end
            }
            Some(_) => return Err(ModelRefusal::InvalidKey(END)),
        };
        let (mut named, mut read) = ([None; NAMES.len()], 0_usize);
        for (token, text) in tokens.strings().enumerate() {
            read += 1;
            if let Some(slot) = NAMES.iter().position(|&name| name == text) {
                named[slot] =
                    Some(u32::try_from(token).map_err(|_| ModelRefusal::InvalidKey(TOKENS))?);
            }
        }
        if read != tokens.len() {
            return Err(ModelRefusal::InvalidKey(TOKENS));
        }
        let mut stops = Self { tokens: [0; MOST], count: 0 };
        stops.keep(end);
        named.into_iter().flatten().for_each(|token| stops.keep(token));
        Ok(stops)
    }

    /// Put a token at its place in the rising order, unless it is there.
    fn keep(&mut self, token: u32) {
        let held = &self.tokens[..self.count];
        let place = held.partition_point(|&other| other < token);
        if held.get(place) == Some(&token) || self.count == MOST {
            return;
        }
        self.tokens.copy_within(place..self.count, place + 1);
        self.tokens[place] = token;
        self.count += 1;
    }

    /// The tokens, in rising order.
    pub fn as_slice(&self) -> &[u32] {
        &self.tokens[..self.count]
    }
}
