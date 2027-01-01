//! Reads the records of what the reference runtime makes of conversations
//! with thinking: fixtures/text/thinking_tokens.tsv, with a small vocabulary,
//! and fixtures/hybrid/conversation_tokens.tsv, with the published one.
//! fixtures/text/README.md describes the lines.
use super::support::{bytes_of, lines, FILL};
use tacosgpu_core::{ChatTemplate, Conversation, ConversationRefusal, Message, Role, Tokenizer};

pub const VOCABULARY: &str = include_str!("../../../../fixtures/text/thinking_vocabulary.tsv");
pub const SMALL: &str = include_str!("../../../../fixtures/text/thinking_tokens.tsv");
pub const PUBLISHED: &str = include_str!("../../../../fixtures/hybrid/conversation_tokens.tsv");
/// The templates of the records, by the names that these give them.
pub const LAYOUTS: [(&str, ChatTemplate); 2] =
    [("bonsai-2", ChatTemplate::TernaryBonsai2), ("bonsai-2.5", ChatTemplate::TernaryBonsai25)];
/// What is asked of the thinking, by the words of the records.
pub const WAYS: [(&str, Option<bool>); 3] =
    [("unset", None), ("on", Some(true)), ("off", Some(false))];

/// A conversation as it was given: for each message its role, its text and its thinking.
pub struct Talk {
    pub name: &'static str,
    given: Vec<(Role, String, String)>,
}

/// What the reference runtime made of a conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Made {
    /// The tokens, a marker typed in a message read as text.
    Tokens(Vec<u32>),
    Refused(&'static str),
}

pub struct Record {
    lines: Vec<Vec<&'static str>>,
    pub talks: Vec<Talk>,
}

fn written(field: &str) -> String {
    let bytes = if field == "-" { Vec::new() } else { bytes_of(field) };
    String::from_utf8(bytes).expect("a text is UTF-8")
}

impl Talk {
    pub fn messages(&self) -> Vec<Message<'_>> {
        let given = self.given.iter();
        given
            .map(|(role, text, thinking)| match role {
                Role::Assistant => Message::answer(thinking, text),
                _ => Message::new(*role, text),
            })
            .collect()
    }

    pub fn holds(&self, role: Role, wanted: &str) -> bool {
        self.given.iter().any(|(found, text, _)| *found == role && text.contains(wanted))
    }

    pub fn has(&self, role: Role) -> bool {
        self.given.iter().any(|(found, ..)| *found == role)
    }

    pub fn thinks(&self) -> bool {
        self.given.iter().any(|(.., thinking)| !thinking.is_empty())
    }
}

impl Record {
    pub fn read(record: &'static str) -> Self {
        let lines = lines(record);
        let mut talks: Vec<Talk> = Vec::new();
        for line in lines.iter().filter(|line| line[0] == "message") {
            if talks.last().map(|talk| talk.name) != Some(line[1]) {
                talks.push(Talk { name: line[1], given: Vec::new() });
            }
            let given = &mut talks.last_mut().unwrap().given;
            assert_eq!(line[2].parse(), Ok(given.len()), "{line:?}");
            let role = [Role::System, Role::User, Role::Assistant]
                .into_iter()
                .find(|role| role.word() == line[3]);
            given.push((role.expect("a role"), written(line[4]), written(line[5])));
        }
        Self { lines, talks }
    }

    /// The lines of a kind, without their first field.
    pub fn of(&self, kind: &str) -> Vec<&[&'static str]> {
        self.lines.iter().filter(|line| line[0] == kind).map(|line| &line[1..]).collect()
    }

    pub fn talk(&self, name: &str) -> &Talk {
        self.talks.iter().find(|talk| talk.name == name).expect(name)
    }

    /// What is recorded for a template, a conversation and a way: a typed marker
    /// read as text where that changes the tokens, else the whole.
    pub fn made(&self, layout: &str, name: &str, way: &str) -> Made {
        let line = |kind: &str| {
            self.lines.iter().find(|line| {
                line[0] == kind
                    && line[1..3] == [layout, name]
                    && line[3].split(',').any(|one| one == way)
            })
        };
        if let Some(line) = line("refused") {
            return Made::Refused(line[4]);
        }
        let line = line("text").or_else(|| line("whole")).expect("an answer");
        let tokens: Vec<u32> = line[5].split(' ').map(|token| token.parse().unwrap()).collect();
        assert_eq!(line[4].parse(), Ok(tokens.len()), "{layout} {name} {way}");
        Made::Tokens(tokens)
    }
}

/// The tokens of a conversation: counted with no row, then written in a row of that length, with
/// the working row that the template asks for the longest text.
pub fn tokens_of(
    template: ChatTemplate,
    tokenizer: &Tokenizer<'_, '_>,
    talk: &Conversation<'_>,
) -> Result<Vec<u32>, ConversationRefusal> {
    let texts = talk.messages.iter().flat_map(|one| [one.text(), one.thinking()]);
    let longest = texts.map(str::len).max().unwrap_or(0);
    let mut working = vec![FILL; template.working_len(longest).unwrap()];
    let mut untouched = [FILL; 4];
    let count = match template.write(tokenizer, talk, &mut working, &mut []) {
        Ok(count) => count,
        Err(refusal) => {
            assert_eq!(template.write(tokenizer, talk, &mut [], &mut untouched), Err(refusal));
            assert_eq!(untouched, [FILL; 4], "a refusal writes nothing and asks for no row");
            return Err(refusal);
        }
    };
    let mut tokens = vec![FILL; count];
    assert_eq!(template.write(tokenizer, talk, &mut working, &mut tokens), Ok(count));
    Ok(tokens)
}
