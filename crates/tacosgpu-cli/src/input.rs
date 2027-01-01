//! Bound bytes before tokenization and count the complete prompt before prefill.
use crate::defaults::Settings;
use crate::{context_row, row, Model, Result, NO_ROOM};
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use tacosgpu_core::{ChatTemplate, Conversation, Markers, Message, Resolved, Role, Tokenizer};

pub enum Mode {
    Plain,
    Chat(Option<PathBuf>),
}

/// What takes the room of a text: `row`, or `context_row` when the context bounds it.
type Room = fn(usize) -> Result<Vec<u8>>;

/// Store at most one extra byte to distinguish exact fit from overflow.
/// Avoid unbounded reads even if a file grows after a metadata check.
pub(crate) fn bounded(mut source: impl Read, limit: usize, room: Room) -> Result<Vec<u8>> {
    // No room is that long: past the largest count, `room` says so in its own words.
    let mut buffer = room(limit.saturating_add(1))?;
    let mut used = 0;
    while used <= limit {
        match source.read(&mut buffer[used..]) {
            Ok(0) => {
                buffer.truncate(used);
                return Ok(buffer);
            }
            Ok(count) => used += count,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return Err("cannot read input"),
        }
    }
    Err("input exceeds byte limit")
}

/// The bytes that one token ID may take: ten digits and two separators.
const ID_BYTES: usize = 12;

pub fn read_text(source: impl Read, limit: usize) -> Result<String> {
    text_in(source, limit, row)
}

fn text_in(source: impl Read, limit: usize, room: Room) -> Result<String> {
    let bytes = bounded(source, limit, room)?;
    if bytes.is_empty() {
        return Err("empty input");
    }
    String::from_utf8(bytes).map_err(|_| "input is not UTF-8")
}

impl Model<'_, '_> {
    /// The prompt as the settings of a command say that it is written.
    pub(crate) fn asked(
        &self,
        settings: &Settings<'_>,
        resolved: &Resolved<'_>,
        source: impl Read,
    ) -> Result<Vec<u32>> {
        let system = || settings.path("system-file").map(Path::to_path_buf);
        match (resolved.switch("prompt-ids"), resolved.switch("chat")) {
            (true, _) => self.prompt_ids(source),
            (false, true) => self.prompt(source, Mode::Chat(system())),
            (false, false) => self.prompt(source, Mode::Plain),
        }
    }

    /// Preserve all user bytes, including newlines and marker-like strings.
    pub fn prompt(&self, source: impl Read, mode: Mode) -> Result<Vec<u32>> {
        let limit = self.context.checked_mul(self.longest).ok_or(NO_ROOM)?;
        match mode {
            Mode::Plain => {
                let text = text_in(source, limit, context_row)?;
                let width = Tokenizer::working_len(text.len()).ok_or("text too long")?;
                let mut working = row(width)?;
                self.encode(|ids| {
                    self.tokenizer
                        .encode(&text, Markers::AsText, &mut working, ids)
                        .map_err(|_| "cannot tokenize input")
                })
            }
            Mode::Chat(path) => {
                let template =
                    ChatTemplate::read(&self.gguf).map_err(|_| "unknown chat template")?;
                let system = match path {
                    Some(path) => {
                        let file = File::open(path).map_err(|_| "cannot open system file")?;
                        text_in(file, limit, context_row)?
                    }
                    None => String::new(),
                };
                let user = text_in(source, limit - system.len(), context_row)?;
                let messages =
                    [Message::new(Role::System, &system), Message::new(Role::User, &user)];
                let first = usize::from(system.is_empty());
                let talk = Conversation::new(&messages[first..]);
                let width =
                    template.working_len(system.len().max(user.len())).ok_or("text too long")?;
                let mut working = row(width)?;
                self.encode(|ids| {
                    template
                        .write(&self.tokenizer, &talk, &mut working, ids)
                        .map_err(|_| "cannot encode conversation")
                })
            }
        }
    }

    /// The prompt given as token IDs: unsigned decimal integers, separated by
    /// white space or commas. Refused before any computation: no ID, an ID
    /// that is badly written or outside the vocabulary, more IDs than the
    /// context holds.
    pub fn prompt_ids(&self, source: impl Read) -> Result<Vec<u32>> {
        let limit = self.context.checked_mul(ID_BYTES).ok_or(NO_ROOM)?;
        let text = text_in(source, limit, context_row)?;
        let mut ids = context_row(self.context)?;
        ids.clear();
        let separator = |letter: char| letter == ',' || letter.is_whitespace();
        for word in text.split(separator).filter(|word| !word.is_empty()) {
            if !word.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err("a token id is not an unsigned decimal integer");
            }
            let known = |id: &u32| (*id as usize) < self.tokenizer.token_count();
            let id =
                word.parse().ok().filter(known).ok_or("a token id is outside the vocabulary")?;
            if ids.len() == self.context {
                return Err("prompt exceeds context");
            }
            ids.push(id);
        }
        if ids.is_empty() {
            return Err("no token id given");
        }
        Ok(ids)
    }

    fn encode(&self, mut write: impl FnMut(&mut [u32]) -> Result<usize>) -> Result<Vec<u32>> {
        let count = write(&mut [])?;
        if count > self.context {
            return Err("prompt exceeds context");
        }
        let mut ids = row(count)?;
        if count == 0 || write(&mut ids)? != count {
            return Err("invalid prompt length");
        }
        Ok(ids)
    }
}
