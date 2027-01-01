//! The vocabularies that serve a template, and the conversations that it
//! writes as the engine does.
use super::layout::Layout;
use super::message::{Conversation, Role};
use super::refusal::ConversationRefusal;
use super::sheet::{Mark, MARKERS};
use crate::{Markers, Tokenizer};

/// The two marks of a message that the answer of a tool makes: the templates
/// that want a question do not count it as one.
const TOOL_RESPONSE: [&str; 2] = ["<tool_response>", "</tool_response>"];

/// The tokens of the markers of a template. Each must be one marker of the
/// vocabulary, and the one that ends a turn must be its end token.
pub(super) fn marks_of(tokenizer: &Tokenizer<'_, '_>) -> Result<[u32; 4], ConversationRefusal> {
    let mut found = [0_u32; 4];
    for (token, marker) in found.iter_mut().zip(MARKERS) {
        // With no working row, only a marker gives a token.
        let one = core::slice::from_mut(token);
        if tokenizer.encode(marker, Markers::AsTokens, &mut [], one) != Ok(1) {
            return Err(ConversationRefusal::Marker(marker));
        }
    }
    if found[Mark::TurnEnd as usize] != tokenizer.end_token() {
        return Err(ConversationRefusal::EndToken);
    }
    Ok(found)
}

/// A text as the template takes it: without the white space of ASCII at its
/// two ends, if it takes it off.
pub(super) fn taken<'a>(layout: &Layout, text: &'a str) -> &'a str {
    if layout.trims {
        text.trim_matches(|character| matches!(character, ' ' | '\t'..='\r'))
    } else {
        text
    }
}

/// Look at a conversation before anything is written. Gives the place of the
/// last question, or 0 for a template that wants none.
pub(super) fn last_question(
    layout: &Layout,
    conversation: &Conversation<'_>,
) -> Result<usize, ConversationRefusal> {
    let messages = conversation.messages;
    let Some(last) = messages.last() else {
        return Err(ConversationRefusal::NoMessage);
    };
    let carried = messages.iter().any(|message| !message.thinking().is_empty());
    if !layout.thinks() && (conversation.think == Some(true) || carried) {
        return Err(ConversationRefusal::NoThinking);
    }
    if last.role() == Role::Assistant {
        return Err(ConversationRefusal::AnswerLast);
    }
    let cut = messages.iter().position(|message| {
        message.role() == Role::Assistant
            && message.thinking().is_empty()
            && message.text().contains(MARKERS[Mark::ThinkEnd as usize])
    });
    if let Some(message) = cut.filter(|_| layout.cuts_answers) {
        return Err(ConversationRefusal::AnswerThinks { message });
    }
    if !layout.ordered {
        return Ok(0);
    }
    let later = messages.iter().skip(1).position(|message| message.role() == Role::System);
    if let Some(place) = later {
        return Err(ConversationRefusal::SystemNotFirst { message: place + 1 });
    }
    let question = messages.iter().rposition(|message| {
        let text = taken(layout, message.text());
        let [open, close] = TOOL_RESPONSE;
        message.role() == Role::User && !(text.starts_with(open) && text.ends_with(close))
    });
    question.ok_or(ConversationRefusal::NoQuestion)
}
