//! A conversation of several turns, as the command reads it: one message a line, a word, a tab,
//! then its text. The word is `system`, `user` or `assistant`, and `thinking` for what the model
//! thought before the `assistant` line that follows. In a text `\n`, `\t`, `\r` and `\\` stand for
//! a line end, a tab, a carriage return and a backslash; the rest is the text as it is.
//!
//! A refusal gives the number of its line, and its word when it is one of these four: nothing else
//! of what was written is quoted.
use std::io::Read;
use tacosgpu_core::{Message, Role};

const THINKING: &str = "thinking";
const ROLES: [Role; 3] = [Role::System, Role::User, Role::Assistant];

/// The messages of a conversation, in their order, with the text that they hold.
#[derive(Debug, PartialEq, Eq)]
pub struct Turns(Vec<Turn>);

#[derive(Debug, PartialEq, Eq)]
struct Turn {
    role: Role,
    thinking: String,
    text: String,
}

impl Turns {
    /// Read a conversation to the end of `source`. Its bytes have no bound of ours: a template may
    /// leave out what the model thought, and the context is held to the tokens of the rest.
    pub fn read(mut source: impl Read) -> Result<Self, String> {
        let mut bytes = Vec::new();
        source.read_to_end(&mut bytes).map_err(|_| "cannot read input")?;
        let written = std::str::from_utf8(&bytes).map_err(|_| "input is not UTF-8")?;
        if written.is_empty() {
            return Err("empty input".into());
        }
        // A thinking waits for its answer, with the number of its line.
        let (mut turns, mut thought) = (Vec::new(), None::<(usize, String)>);
        // The last line may have its end, or not.
        let lines = written.strip_suffix('\n').unwrap_or(written).split('\n');
        for (number, line) in (1..).zip(lines) {
            let (word, text) = line
                .split_once('\t')
                .ok_or_else(|| format!("line {number} of the conversation: no tab"))?;
            let role = ROLES.into_iter().find(|role| role.word() == word);
            if role.is_none() && word != THINKING {
                let known = "system, user, assistant or thinking";
                return Err(format!("line {number} of the conversation: it starts by no {known}"));
            }
            let text = plain(text).ok_or_else(|| {
                let known = "a backslash is followed by none of n, t, r and \\";
                format!("line {number} of the conversation, {word}: {known}")
            })?;
            match (role, thought.take()) {
                (None, None) => thought = Some((number, text)),
                (Some(Role::Assistant), Some((_, thinking))) => {
                    turns.push(Turn { role: Role::Assistant, thinking, text });
                }
                (Some(role), None) => turns.push(Turn { role, thinking: String::new(), text }),
                (_, Some((number, _))) => return Err(alone(number)),
            }
        }
        match thought {
            None => Ok(Self(turns)),
            Some((number, _)) => Err(alone(number)),
        }
    }

    pub fn messages(&self) -> Vec<Message<'_>> {
        let turns = self.0.iter().map(|turn| match turn.role {
            Role::Assistant => Message::answer(&turn.thinking, &turn.text),
            role => Message::new(role, &turn.text),
        });
        turns.collect()
    }
}

fn alone(number: usize) -> String {
    format!("line {number} of the conversation, {THINKING}: no assistant line right after it")
}

/// The text that a line writes, unless a backslash stands for nothing.
fn plain(written: &str) -> Option<String> {
    let mut letters = written.chars();
    let mut text = String::with_capacity(written.len());
    while let Some(letter) = letters.next() {
        text.push(match letter {
            '\\' => match letters.next()? {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                '\\' => '\\',
                _ => return None,
            },
            letter => letter,
        });
    }
    Some(text)
}
