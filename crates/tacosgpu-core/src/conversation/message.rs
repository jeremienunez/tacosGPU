//! A message of a conversation: who says it, and its text.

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

/// One message. Its text is taken as it is: nothing is trimmed, and no
/// marker written in it is read as a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Message<'a> {
    pub role: Role,
    pub text: &'a str,
}
