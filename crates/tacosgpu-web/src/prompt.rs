//! What one request asks the model to read: a text to continue, a conversation to answer, or
//! tokens that are given by their numbers. All become tokens in the row of one context.
//!
//! The page lends a conversation as records, one per message: a role byte
//! (0 system, 1 user, 2 assistant), the byte length of the text on 32 bits,
//! little-endian, then the text. What the model thought before an answer is a record of its own,
//! of byte 3, right before that answer. The records fill the input exactly. The page writes the
//! numbers of tokens in decimal digits, with a comma between two.
use super::{check_input, check_request, row, settings, Failure, Refusal};
use tacosgpu_core::{
    ChatTemplate, Conversation, ConversationRefusal, Markers, Message, ReplyOut, Role, Tokenizer,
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
    /// Message records, laid out by the chat template of the file. The thinking before the answer
    /// is asked, refused, or not chosen: the template then decides.
    Chat(Option<bool>),
    /// The numbers of tokens in the vocabulary of the file, continued as they are.
    Ids,
}

impl Input {
    /// A conversation, with the choice that the page writes as a number: 0 when it does not choose
    /// whether the model thinks first, 1 when it asks for it, 2 when it refuses it.
    pub fn chat(think: u32) -> Self {
        Self::Chat((think != 0).then_some(think == 1))
    }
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
/// What the model thought before is not counted here: its template may leave it out, and the
/// context then holds the rest.
pub(super) fn check_bytes(
    (bytes, input): (&[u8], Input),
    room: usize,
    context: usize,
) -> Result<(), Refusal> {
    let mut size = bytes.len();
    if size > room && matches!(input, Input::Chat(_)) {
        let messages = messages(bytes)?;
        let thought = messages.iter().map(|one| one.thinking().len()).filter(|&size| size > 0);
        size -= thought.map(|size| size + HEADER).sum::<usize>();
    }
    if size <= room {
        return Ok(());
    }
    let says = format!("the request has {size} bytes, and {context} tokens write {room} at most");
    Err(refused(Some("context"), says))
}

/// Read the records of a conversation. Every byte must belong to one, and a thinking to the answer
/// that follows it. Their count has no bound of its own: the context refuses what it cannot hold.
pub fn messages(mut bytes: &[u8]) -> Result<Vec<Message<'_>>, Failure> {
    let bad = Failure::InvalidPrompt;
    let mut found = Vec::new();
    found.try_reserve_exact(bytes.len() / HEADER).map_err(|_| Failure::InsufficientMemory)?;
    let mut thinking = None;
    while !bytes.is_empty() {
        let (head, rest) = bytes.split_at_checked(HEADER).ok_or(bad)?;
        let size = u32::from_le_bytes([head[1], head[2], head[3], head[4]]);
        let size = usize::try_from(size).map_err(|_| bad)?;
        let (text, rest) = rest.split_at_checked(size).ok_or(bad)?;
        let text = std::str::from_utf8(text).map_err(|_| bad)?;
        bytes = rest;
        found.push(match (head[0], thinking.take()) {
            (0, None) => Message::new(Role::System, text),
            (1, None) => Message::new(Role::User, text),
            (2, before) => Message::answer(before.unwrap_or_default(), text),
            (3, None) => {
                thinking = Some(text);
                continue;
            }
            _ => return Err(bad),
        });
    }
    if found.is_empty() || thinking.is_some() {
        return Err(bad);
    }
    Ok(found)
}

/// Write the tokens of a request in `ids`, the row of the context, and give
/// their count. One token too many refuses the request, and the refusal counts them all.
pub(super) fn encode(
    template: Option<ChatTemplate>,
    tokenizer: &Tokenizer<'_, '_>,
    (bytes, input): (&[u8], Input),
    limit: usize,
    ids: &mut [u32],
) -> Result<usize, Refusal> {
    let (size, context) = (bytes.len(), ids.len());
    check_input(size, limit).map_err(|_| reason(size, 0, limit, context))?;
    let count = match input {
        Input::Text => text(tokenizer, utf8(bytes)?, ids)?,
        Input::Chat(think) => conversation(template, tokenizer, (bytes, think), ids)?,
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

/// How the answer to a request is read: that of a conversation may think first.
pub(super) fn reply(
    template: Option<ChatTemplate>,
    tokenizer: &Tokenizer<'_, '_>,
    input: Input,
) -> Result<ReplyOut, Refusal> {
    let Input::Chat(think) = input else { return Ok(ReplyOut::plain()) };
    let template = template.ok_or(Failure::InvalidModel)?;
    template.reply(tokenizer, think).map_err(|refusal| refused(None, refusal.to_string()))
}

fn conversation(
    template: Option<ChatTemplate>,
    tokenizer: &Tokenizer<'_, '_>,
    (bytes, think): (&[u8], Option<bool>),
    ids: &mut [u32],
) -> Result<usize, Refusal> {
    let messages = messages(bytes)?;
    let template = template.ok_or(Failure::InvalidModel)?;
    // The row serves one text at a time: the longest is enough, whatever the conversation has.
    let texts = messages.iter().map(|one| one.text().len().max(one.thinking().len()));
    let mut work = working(template.working_len(texts.max().unwrap_or(0)))?;
    match template.write(tokenizer, &Conversation { messages: &messages, think }, &mut work, ids) {
        Ok(tokens) | Err(ConversationRefusal::TokensTooShort { tokens }) => Ok(tokens),
        Err(refusal) => {
            let asked = (refusal == ConversationRefusal::NoThinking).then_some("think");
            Err(refused(asked, refusal.to_string()))
        }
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
