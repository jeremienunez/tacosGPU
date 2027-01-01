//! A conversation written as the tokens of the model: the markers of the
//! template, by the tokens that the vocabulary gives for them, and around
//! them the roles, the new lines and the texts, read with no marker. What is
//! written, and where, is what the card of the template says.
use super::accept::{accept_conversation, marks_of, taken};
use super::layout::{Layout, PastThinking};
use super::message::{Conversation, Message, Role};
use super::refusal::ConversationRefusal;
use super::sheet::{Mark, Row, Sheet, Size};
use super::template::ChatTemplate;
use crate::Tokenizer;

impl ChatTemplate {
    /// Write the tokens of a conversation, then of the opening of the answer,
    /// in `tokens`, and give their count.
    ///
    /// A marker of the template is written by the token that the vocabulary
    /// gives for it alone. Everything else is read with no marker: a marker
    /// that a person typed is ordinary text, and no other marker of the
    /// vocabulary can take the place of one of the template.
    ///
    /// An empty row of tokens asks for the count alone. Any other row must
    /// hold every token: if it is too short, the refusal gives the count,
    /// and the row holds the first tokens. `working` is lent for the time of
    /// the call. The vocabulary is looked at first, then the conversation,
    /// and nothing is written before both are accepted.
    pub fn write(
        self,
        tokenizer: &Tokenizer<'_, '_>,
        conversation: &Conversation<'_>,
        working: &mut [u32],
        tokens: &mut [u32],
    ) -> Result<usize, ConversationRefusal> {
        let layout = self.layout();
        let marks = marks_of(tokenizer)?;
        let question = accept_conversation(layout, conversation)?;
        let talk = Talk { layout, conversation, question };
        talk.on(&mut Size::default())?;
        let mut row = Row { tokenizer, marks, joins: layout.joins, working, tokens, count: 0 };
        talk.on(&mut row)?;
        row.done()
    }
}

/// A conversation that was accepted, and the card that it is written by.
struct Talk<'t> {
    layout: &'static Layout,
    conversation: &'t Conversation<'t>,
    /// The place of the last question.
    question: usize,
}

impl Talk<'_> {
    fn on(&self, sheet: &mut impl Sheet) -> Result<(), ConversationRefusal> {
        let mut messages = self.conversation.messages.iter().enumerate();
        if self.layout.ordered {
            // The system message has a place of its own, the first one.
            let first = self.conversation.messages.first();
            let given = first.filter(|message| message.role() == Role::System);
            self.system(given.map(|message| taken(self.layout, message.text())), sheet)?;
            if given.is_some() {
                messages.next();
            }
        }
        for (place, message) in messages {
            self.message(place, message, sheet)?;
        }
        self.opening(sheet)
    }

    /// The system turn of a template that gives it a place of its own: the
    /// sentence of the template if it has one, then the message if there is
    /// one.
    fn system(
        &self,
        given: Option<&str>,
        sheet: &mut impl Sheet,
    ) -> Result<(), ConversationRefusal> {
        let own = self.layout.instruction;
        let sentence = own.filter(|_| self.conversation.think != Some(false));
        // A template that has a sentence writes no empty message.
        let given = given.filter(|text| own.is_none() || !text.is_empty());
        let Some(first) = sentence.or(given) else {
            return Ok(());
        };
        begin(Role::System, sheet)?;
        match given.filter(|_| sentence.is_some()) {
            Some(text) => {
                // The sentence ends with a point, which takes the line ends
                // after it: what follows them is cut alone.
                sheet.text(1, first, 2)?;
                sheet.text(0, text, 0)?;
            }
            None => sheet.text(1, first, 0)?,
        }
        end(sheet)
    }

    fn message(
        &self,
        place: usize,
        message: &Message<'_>,
        sheet: &mut impl Sheet,
    ) -> Result<(), ConversationRefusal> {
        let text = taken(self.layout, message.text());
        let keeps = match self.layout.past {
            PastThinking::Absent => false,
            PastThinking::SinceQuestion => place > self.question,
            PastThinking::Always => true,
        };
        begin(message.role(), sheet)?;
        if keeps && message.role() == Role::Assistant {
            sheet.text(1, "", 0)?;
            sheet.marker(Mark::Think)?;
            sheet.text(1, taken(self.layout, message.thinking()), 1)?;
            sheet.marker(Mark::ThinkEnd)?;
            sheet.text(2, text, 0)?;
        } else {
            sheet.text(1, text, 0)?;
        }
        end(sheet)
    }

    /// The opening of the answer: its role, then a think block, left open
    /// where the answer may think.
    fn opening(&self, sheet: &mut impl Sheet) -> Result<(), ConversationRefusal> {
        begin(Role::Assistant, sheet)?;
        sheet.text(1, "", 0)?;
        sheet.marker(Mark::Think)?;
        if self.layout.opens_thinking(self.conversation.think) {
            return sheet.text(1, "", 0);
        }
        sheet.text(2, "", 0)?;
        sheet.marker(Mark::ThinkEnd)?;
        sheet.text(2, "", 0)
    }
}

/// The beginning of a turn. The line end after the role is cut with the text.
fn begin(role: Role, sheet: &mut impl Sheet) -> Result<(), ConversationRefusal> {
    sheet.marker(Mark::Turn)?;
    sheet.text(0, role.word(), 0)
}

fn end(sheet: &mut impl Sheet) -> Result<(), ConversationRefusal> {
    sheet.marker(Mark::TurnEnd)?;
    sheet.text(1, "", 0)
}
