//! A conversation: from messages to the tokens of the model.
//!
//! A model file stores a chat template, a small program that lays a
//! conversation out as one text. The engine runs no template. It knows a few
//! templates by the fingerprint of their text, and writes the layout that
//! each writes for messages that are plain texts. The markers of a template
//! are written by the tokens that the vocabulary gives for them; the roles,
//! the new lines and the texts are read with no marker. The layouts, the
//! refusals and where each expected token comes from are in docs/TEXT.md.
//!
//! What each file of this folder holds:
//!
//! - `fingerprint`: the SHA-256 of some bytes.
//! - `layout`: a constant card for each known template: what it does of the
//!   texts, of the system message and of the thinking.
//! - `template`: `ChatTemplate`, the templates that the engine knows, how
//!   one is recognised in a file, and the working row that it asks for.
//! - `message`: a message, the three roles, and a conversation.
//! - `accept`: the vocabularies and the conversations that a template takes.
//! - `write`: what is written of a conversation, and where, as the card says.
//! - `sheet`: where it is written: on a count of bytes, then in the row of
//!   tokens that the caller lends.
//! - `reply`: the tokens of an answer given back as text, thinking apart.
//! - `refusal`: every reason for which a file gives no template, and a
//!   template no conversation.
mod accept;
mod fingerprint;
mod layout;
mod message;
mod refusal;
mod reply;
mod sheet;
mod template;
mod write;

pub use fingerprint::sha256;
pub use message::{Conversation, Message, Role};
pub use refusal::ConversationRefusal;
pub use reply::{ReplyOut, ReplyPart, ReplyPiece};
pub use template::ChatTemplate;
