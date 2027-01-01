//! What one request asks the model to read: a text to continue, a conversation to answer, or
//! tokens that are given by their numbers. All become tokens in the row of one context.
//!
//! The page lends a conversation as records, one per message: a role byte
//! (0 system, 1 user, 2 assistant), the byte length of the text on 32 bits,
//! little-endian, then the text. The records fill the input exactly. It writes the numbers of
//! tokens in decimal digits, with a comma between two.
use super::{check_input, check_request, row, settings, Failure, Refusal};
use tacosgpu_core::{
    ChatTemplate, Conversation, ConversationRefusal, Gguf, Markers, Message, Role, Tokenizer,
    TokenizerRefusal,
};

/// Bytes of a record before its text: the role, then the length of the text.
pub const HEADER: usize = 5;
/// Bytes of a token that is given by its number: the most digits, and the comma after them.
pub const ID: usize = u32::MAX.ilog10() as usize + 2;
/// What stands between two numbers.
const NEXT: char = ',';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// UTF-8 text, continued as it is.
    Text,
    /// Message records, laid out by the chat template of the file.
    Chat,
    /// The numbers of tokens in the vocabulary of the file, continued as they are.
    Ids,
}

/// A request that is not taken, with the setting that another value of lifts it.
fn refused(setting: Option<&'static str>, says: impl Into<String>) -> Refusal {
    Refusal { code: Failure::InvalidPrompt, setting, says: says.into() }
}

/// Why `check_request` does not take a request of these lengths.
fn reason(bytes: usize, tokens: usize, limit: usize, context: usize) -> Refusal {
    match (limit, bytes, tokens) {
        (0, ..) => refused(Some("max-new-tokens"), "a quota is of one token or more"),
        (_, 0, _) => refused(None, "the request is empty"),
        (.., 0) => refused(None, "the request gives no token"),
        _ => {
            let says = format!("the prompt has {tokens} tokens, and the context holds {context}");
            refused(Some("context"), says)
        }
    }
}

/// Refuse a request of more bytes than `room`, the most that `context` tokens could ever write.
pub(super) fn check_bytes(bytes: usize, room: usize, context: usize) -> Result<(), Refusal> {
    if bytes <= room {
        return Ok(());
    }
    let says = format!("the request has {bytes} bytes, and {context} tokens write {room} at most");
    Err(refused(Some("context"), says))
}

/// Read the records of a conversation. Every byte must belong to one. Their
/// count has no bound of its own: the context refuses what it cannot hold.
pub fn messages(mut bytes: &[u8]) -> Result<Vec<Message<'_>>, Failure> {
    let bad = Failure::InvalidPrompt;
    let mut found = Vec::new();
    found.try_reserve_exact(bytes.len() / HEADER).map_err(|_| Failure::InsufficientMemory)?;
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
        found.push(Message::new(role, text));
        bytes = rest;
    }
    if found.is_empty() {
        return Err(bad);
    }
    Ok(found)
}

/// Write the tokens of a request in `ids`, the row of the context, and give
/// their count. One token too many refuses the request, and the refusal counts them all.
pub(super) fn encode(
    gguf: &Gguf<'_, '_>,
    tokenizer: &Tokenizer<'_, '_>,
    (bytes, input): (&[u8], Input),
    limit: usize,
    ids: &mut [u32],
) -> Result<usize, Refusal> {
    let (size, context) = (bytes.len(), ids.len());
    check_input(size, limit).map_err(|_| reason(size, 0, limit, context))?;
    let count = match input {
        Input::Text => text(tokenizer, utf8(bytes)?, ids)?,
        Input::Chat => conversation(gguf, tokenizer, bytes, ids)?,
        Input::Ids => numbers(tokenizer.token_count(), utf8(bytes)?, ids)?,
    };
    check_request(size, count, limit, context).map_err(|_| reason(size, count, limit, context))?;
    Ok(count)
}

fn utf8(bytes: &[u8]) -> Result<&str, Refusal> {
    std::str::from_utf8(bytes).map_err(|_| refused(None, "the request is not written in UTF-8"))
}

fn text(tokenizer: &Tokenizer<'_, '_>, text: &str, ids: &mut [u32]) -> Result<usize, Refusal> {
    let mut work = working(Tokenizer::working_len(text.len()))?;
    match tokenizer.encode(text, Markers::AsText, &mut work, ids) {
        Ok(tokens) | Err(TokenizerRefusal::TokensTooShort { tokens }) => Ok(tokens),
        Err(refusal) => Err(refused(None, refusal.to_string())),
    }
}

fn conversation(
    gguf: &Gguf<'_, '_>,
    tokenizer: &Tokenizer<'_, '_>,
    bytes: &[u8],
    ids: &mut [u32],
) -> Result<usize, Refusal> {
    let messages = messages(bytes)?;
    // The page does not hear a thinking apart from its answer yet: a model that thinks is closed.
    let template = ChatTemplate::read(gguf).ok().filter(|template| !template.thinks());
    let template = template.ok_or(Failure::InvalidModel)?;
    let mut work = working(template.working_len(bytes.len()))?;
    match template.write(tokenizer, &Conversation::new(&messages), &mut work, ids) {
        Ok(tokens) | Err(ConversationRefusal::TokensTooShort { tokens }) => Ok(tokens),
        Err(refusal) => Err(refused(None, refusal.to_string())),
    }
}

/// The numbers of tokens of a vocabulary of `known`. A fault is told by its place, from 0.
fn numbers(known: usize, text: &str, ids: &mut [u32]) -> Result<usize, Refusal> {
    let mut tokens = 0;
    for word in text.split(NEXT) {
        let id = settings::count(word).and_then(|id| u32::try_from(id).ok());
        let id = id.filter(|&id| usize::try_from(id).is_ok_and(|id| id < known));
        let says = || format!("expected numbers below {known}: the one at place {tokens} is none");
        let id = id.ok_or_else(|| refused(Some("prompt-ids"), says()))?;
        if let Some(place) = ids.get_mut(tokens) {
            *place = id;
        }
        tokens += 1;
    }
    Ok(tokens)
}

/// The row that an encoder works in. Nothing of it is kept.
fn working(numbers: Option<usize>) -> Result<Vec<u32>, Failure> {
    row(numbers.ok_or(Failure::InsufficientMemory)?)
}
