//! A conversation written as the tokens of the model: the markers of the
//! template, by the tokens that the vocabulary gives for them, and around
//! them the roles, the new lines and the text of each message, read with no
//! marker.
use super::message::{Message, Role};
use super::refusal::ConversationRefusal;
use super::template::ChatTemplate;
use crate::{Markers, Tokenizer, TokenizerRefusal};

/// The markers that the template writes: the beginning and the end of a
/// turn, the beginning and the end of a think block.
const MARKERS: [&str; 4] = ["<|im_start|>", "<|im_end|>", "<think>", THINK_END];
/// The end of a think block. An answer that holds it is not written as given.
const THINK_END: &str = "</think>";
/// What the template writes after a role and after a turn, then inside an
/// empty think block and after it.
const NEW_LINE: &str = "\n";
const TWO_LINES: &str = "\n\n";

impl ChatTemplate {
    /// Write the tokens of `messages`, then of the opening of the answer, in
    /// `tokens`, and give their count.
    ///
    /// A marker of the template is written by the token that the vocabulary
    /// gives for it alone. The roles, the new lines and the text of a
    /// message are each read alone, with no marker: a marker that a person
    /// typed is ordinary text, and no other marker of the vocabulary can
    /// take the place of one of the template.
    ///
    /// An empty row of tokens asks for the count alone. Any other row must
    /// hold every token: if it is too short, the refusal gives the count,
    /// and the row holds the first tokens. `working` is lent for the time of
    /// the call. The vocabulary is looked at first, then the conversation,
    /// and nothing is written before both are accepted.
    pub fn write(
        self,
        tokenizer: &Tokenizer<'_, '_>,
        messages: &[Message<'_>],
        working: &mut [u32],
        tokens: &mut [u32],
    ) -> Result<usize, ConversationRefusal> {
        // One template is known: a second one would not compile here.
        let Self::PinnedBonsai = self;
        let [turn, turn_end, think, think_end] = fits(tokenizer)?;
        accepted(messages)?;
        let mut row = Row { tokenizer, working, tokens, count: 0 };
        for message in messages {
            row.marker(turn);
            row.text(message.role.word())?;
            row.text(NEW_LINE)?;
            row.text(message.text)?;
            row.marker(turn_end);
            row.text(NEW_LINE)?;
        }
        // The opening of the answer: its role, then an empty think block.
        row.marker(turn);
        row.text(Role::Assistant.word())?;
        row.text(NEW_LINE)?;
        row.marker(think);
        row.text(TWO_LINES)?;
        row.marker(think_end);
        row.text(TWO_LINES)?;
        row.done()
    }
}

/// Each marker of the template must be one marker of the vocabulary, and the
/// one that ends a turn must be its end token. Gives their tokens.
fn fits(tokenizer: &Tokenizer<'_, '_>) -> Result<[u32; 4], ConversationRefusal> {
    let mut found = [0_u32; 4];
    for (token, marker) in found.iter_mut().zip(MARKERS) {
        // With no working row, only a marker gives a token.
        let one = core::slice::from_mut(token);
        if tokenizer.encode(marker, Markers::AsTokens, &mut [], one) != Ok(1) {
            return Err(ConversationRefusal::Marker(marker));
        }
    }
    if found[1] != tokenizer.end_token() {
        return Err(ConversationRefusal::EndToken);
    }
    Ok(found)
}

/// The conversations that the template writes as the engine does: at least
/// one message, no answer in the last place, no answer that holds the end of
/// a think block, and no more bytes than a row of tokens can have tokens.
fn accepted(messages: &[Message<'_>]) -> Result<(), ConversationRefusal> {
    let Some(last) = messages.last() else {
        return Err(ConversationRefusal::NoMessage);
    };
    if last.role == Role::Assistant {
        return Err(ConversationRefusal::AnswerLast);
    }
    let thinks =
        |message: &Message<'_>| message.role == Role::Assistant && message.text.contains(THINK_END);
    if let Some(message) = messages.iter().position(thinks) {
        return Err(ConversationRefusal::AnswerThinks { message });
    }
    // The bytes of the text that the template writes. A token is one of
    // them or more, and takes four bytes in a row of tokens.
    let [turn, turn_end, think, think_end] = MARKERS.map(str::len);
    let around = turn + turn_end + 2 * NEW_LINE.len();
    let answer = turn + Role::Assistant.word().len() + NEW_LINE.len();
    let answer = answer + think + think_end + 2 * TWO_LINES.len();
    let bytes = messages.iter().try_fold(answer, |bytes: usize, message| {
        let turn = around + message.role.word().len();
        bytes.checked_add(turn)?.checked_add(message.text.len())
    });
    match bytes {
        Some(bytes) if bytes <= isize::MAX as usize / 4 => Ok(()),
        _ => Err(ConversationRefusal::SizeOverflow),
    }
}

/// The row of tokens of the caller, and how many tokens the conversation has
/// given.
struct Row<'r, 't, 'a, 'i> {
    tokenizer: &'t Tokenizer<'a, 'i>,
    working: &'r mut [u32],
    tokens: &'r mut [u32],
    count: usize,
}

impl Row<'_, '_, '_, '_> {
    /// A marker of the template, by its token: written while the row has
    /// room, and counted in any case.
    fn marker(&mut self, token: u32) {
        if let Some(place) = self.tokens.get_mut(self.count) {
            *place = token;
        }
        self.count += 1;
    }

    /// A role, a text or the new lines of the template, cut alone with no
    /// marker read: its tokens go after those before it, while the row has
    /// room, and are counted in any case.
    fn text(&mut self, given: &str) -> Result<(), ConversationRefusal> {
        let room = self.tokens.get_mut(self.count..).unwrap_or_default();
        match self.tokenizer.encode(given, Markers::AsText, self.working, room) {
            Ok(count) | Err(TokenizerRefusal::TokensTooShort { tokens: count }) => {
                self.count += count;
                Ok(())
            }
            // No row can be that long: `working_len` gives no length either.
            Err(TokenizerRefusal::WorkingTooShort { numbers })
                if numbers > isize::MAX as usize / 4 =>
            {
                Err(ConversationRefusal::SizeOverflow)
            }
            Err(other) => Err(ConversationRefusal::Tokenizer(other)),
        }
    }

    /// How many tokens the conversation gave. An empty row asked only for
    /// this; any other row must hold them all.
    fn done(self) -> Result<usize, ConversationRefusal> {
        if self.tokens.is_empty() || self.count <= self.tokens.len() {
            Ok(self.count)
        } else {
            Err(ConversationRefusal::TokensTooShort { tokens: self.count })
        }
    }
}
