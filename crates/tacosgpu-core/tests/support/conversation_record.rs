//! Builds the file of fixtures/text/small_vocabulary.tsv, a vocabulary made
//! for conversations, and reads the records of what the reference runtime
//! writes for fixed conversations: fixtures/text/small_tokens.tsv and
//! fixtures/bonsai-1.7b/conversation_tokens.tsv. fixtures/text/README.md
//! describes the lines. Makes the calls that write a conversation.
#[path = "vocabulary_record.rs"]
#[allow(dead_code)]
pub mod vocabulary;

use tacosgpu_core::{
    ChatTemplate, Conversation, ConversationRefusal, Gguf, GgufLimits, Message, Role,
};
use tacosgpu_core::{Tokenizer, TokenizerRows};
pub use vocabulary::{bytes_of, fingerprint, lines, Vocabulary};

pub const VOCABULARY: &str = include_str!("../../../../fixtures/text/small_vocabulary.tsv");
pub const SMALL: &str = include_str!("../../../../fixtures/text/small_tokens.tsv");
pub const PINNED: &str = include_str!("../../../../fixtures/bonsai-1.7b/conversation_tokens.tsv");
/// What a row holds before a call: no call may count on it, and it is no token.
pub const FILL: u32 = 0xA5A5_A5A5;
/// The rows that the small vocabulary asks for: 280 starts of tokens, three
/// numbers for each of 15 merges and 256 places for their pairs; then 1,024
/// places to find a token by its text.
pub const ROWS: TokenizerRows = TokenizerRows { index: 280 + 3 * 15 + 256, building: 1024 };
pub const TEMPLATE: ChatTemplate = ChatTemplate::PinnedBonsai;

/// One part of the text that the template wrote for a conversation.
pub struct Part {
    /// Whether the part comes from a message; if not, the template wrote it.
    pub from_message: bool,
    pub bytes: Vec<u8>,
    /// The tokens of the part, cut alone.
    pub tokens: Vec<u32>,
}

/// What the reference runtime wrote for one conversation.
pub struct Recorded {
    pub name: &'static str,
    /// The messages as they were given: a role and a text.
    pub given: Vec<(Role, String)>,
    pub parts: Vec<Part>,
    /// The tokens of the whole text, read with every marker.
    pub whole: Vec<u32>,
    /// The tokens when no marker is read in a part that comes from a
    /// message: in the record of a small vocabulary only.
    pub text: Option<Vec<u32>>,
}

impl Recorded {
    pub fn messages(&self) -> Vec<Message<'_>> {
        self.given.iter().map(|(role, text)| Message::new(*role, text)).collect()
    }

    /// The tokens of the parts, each cut alone, one after the other.
    pub fn apart(&self) -> Vec<u32> {
        self.parts.iter().flat_map(|part| part.tokens.iter().copied()).collect()
    }

    /// The text that the template wrote: the bytes of the parts, end to end.
    pub fn written(&self) -> Vec<u8> {
        self.parts.iter().flat_map(|part| part.bytes.iter().copied()).collect()
    }

    /// The parts that come from a message, in their order.
    pub fn message_parts(&self) -> Vec<&[u8]> {
        self.parts.iter().filter(|part| part.from_message).map(|part| &part.bytes[..]).collect()
    }
}

fn absent(field: &'static str) -> Option<&'static str> {
    Some(field).filter(|&field| field != "-")
}

fn numbers(count: &str, list: &'static str, name: &str) -> Vec<u32> {
    let tokens: Vec<u32> = absent(list)
        .map(|list| list.split(' ').map(|token| token.parse().unwrap()).collect())
        .unwrap_or_default();
    assert_eq!(count.parse(), Ok(tokens.len()), "{name}");
    tokens
}

/// The conversations of a record, in its order. The count that the record
/// states is the count of its conversations.
pub fn recorded(record: &'static str) -> Vec<Recorded> {
    let lines = lines(record);
    let mut found: Vec<Recorded> = Vec::new();
    for line in &lines {
        let name = line[1];
        if line[0] == "message" && found.last().map(|last| last.name) != Some(name) {
            let (given, parts) = (Vec::new(), Vec::new());
            found.push(Recorded { name, given, parts, whole: Vec::new(), text: None });
        }
        let last = found.last_mut().filter(|last| last.name == name);
        match line[..] {
            ["message", _, place, role, written] => {
                let last = last.expect("a message begins a conversation");
                assert_eq!(place.parse(), Ok(last.given.len()), "{name}");
                let role = match role {
                    "system" => Role::System,
                    "user" => Role::User,
                    "assistant" => Role::Assistant,
                    _ => panic!("{name}: {role}"),
                };
                let bytes = absent(written).map(bytes_of).unwrap_or_default();
                last.given.push((role, String::from_utf8(bytes).expect("a text is UTF-8")));
            }
            ["part", _, place, mark, written, count, tokens] => {
                let last = last.expect("a part follows the messages of its conversation");
                assert_eq!(place.parse(), Ok(last.parts.len()), "{name}");
                assert!(["template", "message"].contains(&mark), "{name}: {mark}");
                last.parts.push(Part {
                    from_message: mark == "message",
                    bytes: absent(written).map(bytes_of).unwrap_or_default(),
                    tokens: numbers(count, tokens, name),
                });
            }
            ["whole", _, count, tokens] => {
                last.expect("its conversation").whole = numbers(count, tokens, name);
            }
            ["text", _, count, tokens] => {
                last.expect("its conversation").text = Some(numbers(count, tokens, name));
            }
            ["vocabulary", ..] | ["template", ..] | ["model", ..] | ["count", ..] => {}
            _ => panic!("{line:?}"),
        }
    }
    let stated: Vec<_> =
        lines.iter().filter(|line| line[..2] == ["count", "conversations"]).collect();
    assert_eq!(stated.len(), 1);
    assert_eq!(stated[0][2].parse(), Ok(found.len()));
    // A record of a small vocabulary holds the third way for each conversation.
    let small = lines[0][0] == "vocabulary";
    assert!(found.iter().all(|talk| talk.text.is_some() == small && !talk.whole.is_empty()));
    found
}

pub fn named<'a>(talks: &'a [Recorded], name: &str) -> &'a Recorded {
    talks.iter().find(|talk| talk.name == name).unwrap_or_else(|| panic!("no conversation {name}"))
}

/// The tokenizer of a vocabulary, read from the bytes of its file with rows
/// of the lengths that it asks for.
pub fn with_tokenizer<T>(
    vocabulary: &Vocabulary,
    check: impl FnOnce(&Tokenizer<'_, '_>) -> T,
) -> T {
    let file = vocabulary.bytes();
    let mut places = [0_usize; 16];
    let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut places).expect("the directory");
    let rows = Tokenizer::rows(&gguf).expect("the keys of the vocabulary");
    let (mut index, mut building) = (vec![FILL; rows.index], vec![FILL; rows.building]);
    let tokenizer = Tokenizer::read(&gguf, &mut index, &mut building);
    check(&tokenizer.expect("the vocabulary"))
}

/// The small vocabulary made for conversations.
pub fn small<T>(check: impl FnOnce(&Tokenizer<'_, '_>) -> T) -> T {
    with_tokenizer(&Vocabulary::read(VOCABULARY), check)
}

/// The tokens of a conversation: counted with no row, then written in a row
/// of that length. The working row is the one that the template asks for
/// the longest text.
pub fn tokens_of(
    tokenizer: &Tokenizer<'_, '_>,
    messages: &[Message<'_>],
) -> Result<Vec<u32>, ConversationRefusal> {
    let longest = messages.iter().map(|message| message.text().len()).max().unwrap_or(0);
    let mut working = vec![FILL; TEMPLATE.working_len(longest).unwrap()];
    let talk = Conversation::new(messages);
    let count = TEMPLATE.write(tokenizer, &talk, &mut working, &mut [])?;
    let mut tokens = vec![FILL; count];
    assert_eq!(TEMPLATE.write(tokenizer, &talk, &mut working, &mut tokens), Ok(count));
    Ok(tokens)
}

/// The bytes of some tokens, end to end.
pub fn bytes_of_tokens(tokenizer: &Tokenizer<'_, '_>, tokens: &[u32]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for &token in tokens {
        let count = tokenizer.token_bytes(token, &mut []).expect("a count");
        let start = bytes.len();
        bytes.resize(start + count, 0xA5);
        assert_eq!(tokenizer.token_bytes(token, &mut bytes[start..]), Ok(count), "token {token}");
    }
    bytes
}
