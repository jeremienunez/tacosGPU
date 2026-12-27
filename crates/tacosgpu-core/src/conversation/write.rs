//! A conversation written as the tokens of the model: what the template
//! writes, read with every marker, and the text of each message, read with
//! none.
use super::message::{Message, Role};
use super::refusal::ConversationRefusal;
use super::template::ChatTemplate;
use crate::{Markers, Tokenizer, TokenizerRefusal};

/// What the template writes before a role, after it, and after a text.
const TURN: &str = "<|im_start|>";
const AFTER_ROLE: &str = "\n";
const TURN_END: &str = "<|im_end|>\n";
/// The opening of the answer: its role, then an empty think block.
const ANSWER: &str = "<|im_start|>assistant\n<think>\n\n</think>\n\n";
/// The end of a think block. An answer that holds it is not written as given.
const THINK_END: &str = "</think>";
/// The markers that the template writes. The second one ends a turn.
const MARKERS: [&str; 4] = ["<|im_start|>", "<|im_end|>", "<think>", THINK_END];

impl ChatTemplate {
    /// Write the tokens of `messages`, then of the opening of the answer, in
    /// `tokens`, and give their count.
    ///
    /// What the template writes is read with every marker. The role and the
    /// text of a message are each read alone, with no marker: a marker that
    /// a person typed is ordinary text, and nothing typed joins a token of
    /// the template.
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
        fits(tokenizer)?;
        accepted(messages)?;
        let mut row = Row { tokenizer, working, tokens, count: 0 };
        for message in messages {
            row.template(TURN)?;
            row.text(message.role.word())?;
            row.template(AFTER_ROLE)?;
            row.text(message.text)?;
            row.template(TURN_END)?;
        }
        row.template(ANSWER)?;
        row.done()
    }
}

/// Each marker of the template must be one marker of the vocabulary, and the
/// one that ends a turn must be its end token.
fn fits(tokenizer: &Tokenizer<'_, '_>) -> Result<(), ConversationRefusal> {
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
    Ok(())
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
    let around = TURN.len() + AFTER_ROLE.len() + TURN_END.len();
    let bytes = messages.iter().try_fold(ANSWER.len(), |bytes: usize, message| {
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
    fn template(&mut self, written: &str) -> Result<(), ConversationRefusal> {
        self.part(written, Markers::AsTokens)
    }

    fn text(&mut self, given: &str) -> Result<(), ConversationRefusal> {
        self.part(given, Markers::AsText)
    }

    /// One part, cut alone: its tokens go after those of the parts before
    /// it, while the row has room, and are counted in any case.
    fn part(&mut self, text: &str, markers: Markers) -> Result<(), ConversationRefusal> {
        let room = self.tokens.get_mut(self.count..).unwrap_or_default();
        match self.tokenizer.encode(text, markers, self.working, room) {
            Ok(count) | Err(TokenizerRefusal::TokensTooShort { tokens: count }) => {
                self.count += count;
                Ok(())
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
