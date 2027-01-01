//! Bound bytes before tokenization and count the complete prompt before prefill.
use crate::command::Stop;
use crate::defaults::Settings;
use crate::{context_row, row, Model, Result, Turns, NO_ROOM};
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use tacosgpu_core::{
    ChatTemplate, Conversation, Markers, Message, ReplyOut, Resolved, Role, Tokenizer,
};

pub enum Mode {
    Plain,
    /// One message, after the system message of a file if there is one, and whether the model
    /// thinks before it answers: without a choice, its template decides.
    Chat(Option<PathBuf>, Option<bool>),
}

/// What a command is asked to read. A conversation of several turns is read before the weights:
/// a line that it cannot have is refused at once.
pub(crate) enum Given<R> {
    Text(R),
    Turns(Turns),
}

impl<R: Read> Given<R> {
    pub(crate) fn of(resolved: &Resolved<'_>, source: R) -> std::result::Result<Self, Stop> {
        match resolved.switch("turns") {
            true => Turns::read(source).map(Self::Turns).map_err(Stop::Failed),
            false => Ok(Self::Text(source)),
        }
    }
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

/// The setting that asks for the thinking, or refuses it.
const THINK: &str = "think";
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
        given: Given<impl Read>,
    ) -> Result<Vec<u32>> {
        let system = || settings.path("system-file").map(Path::to_path_buf);
        let think = resolved.switched(THINK);
        let source = match given {
            Given::Text(source) => source,
            Given::Turns(turns) => {
                let talk = Conversation { messages: &turns.messages(), think };
                return self.conversation(self.template()?, &talk);
            }
        };
        match (resolved.switch("prompt-ids"), resolved.switch("chat")) {
            (true, _) => self.prompt_ids(source),
            (false, true) => self.prompt(source, Mode::Chat(system(), think)),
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
            Mode::Chat(path, think) => {
                let template = self.template()?;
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
                self.conversation(template, &Conversation { messages: &messages[first..], think })
            }
        }
    }

    /// The template that the file stores, if the engine knows it.
    fn template(&self) -> Result<ChatTemplate> {
        ChatTemplate::read(&self.gguf).map_err(|_| "unknown chat template")
    }

    /// The tokens of a conversation, of one turn or of several, as `template` lays it out.
    pub fn conversation(
        &self,
        template: ChatTemplate,
        talk: &Conversation<'_>,
    ) -> Result<Vec<u32>> {
        let texts = talk.messages.iter().map(|one| one.text().len().max(one.thinking().len()));
        let width = template.working_len(texts.max().unwrap_or(0)).ok_or("text too long")?;
        let mut working = row(width)?;
        self.encode(|ids| {
            template
                .write(&self.tokenizer, talk, &mut working, ids)
                .map_err(|_| "cannot encode conversation")
        })
    }

    /// How the answer to these settings is read: that of a conversation may think first.
    pub(crate) fn reply(&self, resolved: &Resolved<'_>) -> Result<ReplyOut> {
        if !resolved.switch("chat") {
            return Ok(ReplyOut::plain());
        }
        let reply = self.template()?.reply(&self.tokenizer, resolved.switched(THINK));
        reply.map_err(|_| "cannot read the answer of this vocabulary")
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
