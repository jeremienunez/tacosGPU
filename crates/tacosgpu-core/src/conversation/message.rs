//! A message of a conversation: who says it, its text, and the thinking that
//! came before it; and the conversation that the messages make.

/// Who a message comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The instructions given to the model.
    System,
    /// The person who asks.
    User,
    /// The model: an answer that it gave earlier in the conversation.
    Assistant,
}

impl Role {
    /// The word that a template writes for this role.
    pub const fn word(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
            Self::Assistant => "assistant",
        }
    }
}

/// One message. No marker written in it is read as a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Message<'a> {
    role: Role,
    text: &'a str,
    thinking: &'a str,
}

impl<'a> Message<'a> {
    /// A message that carries no thinking.
    pub const fn new(role: Role, text: &'a str) -> Self {
        Self { role, text, thinking: "" }
    }

    /// An answer that the model gave, and apart from it what it thought
    /// before: an empty text if it did not think. A marker written in either
    /// is text.
    pub const fn answer(thinking: &'a str, text: &'a str) -> Self {
        Self { role: Role::Assistant, text, thinking }
    }

    pub const fn role(&self) -> Role {
        self.role
    }

    pub const fn text(&self) -> &'a str {
        self.text
    }

    /// What the model thought before this answer; empty for any other message.
    pub const fn thinking(&self) -> &'a str {
        self.thinking
    }
}

/// The messages of a conversation, and whether the next answer thinks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Conversation<'a> {
    pub messages: &'a [Message<'a>],
    /// Asked, refused, or not chosen: the template then decides by itself.
    pub think: Option<bool>,
}

impl<'a> Conversation<'a> {
    /// A conversation that says nothing of the thinking.
    pub const fn new(messages: &'a [Message<'a>]) -> Self {
        Self { messages, think: None }
    }
}
