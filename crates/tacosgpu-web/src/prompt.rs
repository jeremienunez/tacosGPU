//! What one request asks the model to read: a text to continue, or a
//! conversation to answer. Both become tokens in the row of one session.
//!
//! JavaScript lends a conversation as records, one per message: a role byte
//! (0 system, 1 user, 2 assistant), the byte length of the text on 32 bits,
//! little-endian, then the text. The records fill the input exactly.
use super::{check_request, row, Failure};
use tacosgpu_core::{ChatTemplate, Gguf, Markers, Message, Role, Tokenizer};

/// The most messages that the records of one request carry. Like the bytes of
/// a request, it bounds what is sent, and does not follow the context.
pub const MESSAGES: usize = 80;
const HEADER: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// UTF-8 text, continued as it is.
    Text,
    /// Message records, laid out by the chat template of the file.
    Chat,
}

/// Read the records of a conversation. Every byte must belong to one.
pub fn messages(mut bytes: &[u8]) -> Result<Vec<Message<'_>>, Failure> {
    let bad = Failure::InvalidPrompt;
    let mut found = Vec::new();
    while !bytes.is_empty() {
        let (head, rest) = bytes.split_at_checked(HEADER).ok_or(bad)?;
        let role = match head[0] {
            0 => Role::System,
            1 => Role::User,
            2 => Role::Assistant,
            _ => return Err(bad),
        };
        let size = u32::from_le_bytes([head[1], head[2], head[3], head[4]]);
        let size = usize::try_from(size).map_err(|_| bad)?;
        let (text, rest) = rest.split_at_checked(size).ok_or(bad)?;
        let text = std::str::from_utf8(text).map_err(|_| bad)?;
        if found.len() == MESSAGES {
            return Err(bad);
        }
        found.push(Message { role, text });
        bytes = rest;
    }
    if found.is_empty() {
        return Err(bad);
    }
    Ok(found)
}

/// Write the tokens of a request and give their count, with room for `limit`
/// in the context that `ids` is the row of.
pub(super) fn encode(
    gguf: &Gguf<'_, '_>,
    tokenizer: &Tokenizer<'_, '_>,
    (bytes, input): (&[u8], Input),
    limit: usize,
    ids: &mut [u32],
) -> Result<usize, Failure> {
    use Failure::{InvalidModel, InvalidPrompt};
    super::check_input(bytes.len(), limit)?;
    let count = match input {
        Input::Text => {
            let text = std::str::from_utf8(bytes).map_err(|_| InvalidPrompt)?;
            let mut work = row(Tokenizer::working_len(text.len()).ok_or(InvalidPrompt)?)?;
            tokenizer.encode(text, Markers::AsText, &mut work, ids).map_err(|_| InvalidPrompt)?
        }
        Input::Chat => {
            let messages = messages(bytes)?;
            let template = ChatTemplate::read(gguf).map_err(|_| InvalidModel)?;
            let mut work = row(template.working_len(bytes.len()).ok_or(InvalidPrompt)?)?;
            template.write(tokenizer, &messages, &mut work, ids).map_err(|_| InvalidPrompt)?
        }
    };
    check_request(bytes.len(), count, limit, ids.len())?;
    Ok(count)
}
