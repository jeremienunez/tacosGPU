//! A conversation: from messages to the tokens of the model.
//!
//! A model file stores a chat template, a small program that lays a
//! conversation out as one text. The engine runs no template. It knows the
//! template of the pinned model by the fingerprint of its text, and writes
//! the layout that this template writes for messages that are plain texts.
//! The markers of the template are written by the tokens that the
//! vocabulary gives for them; the roles, the new lines and the text of a
//! message are read with no marker. The layout, the refusals and where
//! each expected token comes from are in docs/TEXT.md.
//!
//! What each file of this folder holds:
//!
//! - `fingerprint`: the SHA-256 of some bytes.
//! - `template`: `ChatTemplate`, the templates that the engine knows, how
//!   one is recognised in a file, and the working row that it asks for.
//! - `message`: a message, and the three roles.
//! - `write`: the tokens of a conversation, in a row that the caller lends.
//! - `refusal`: every reason for which a file gives no template, and a
//!   template no conversation.
mod fingerprint;
mod message;
mod refusal;
mod template;
mod write;

pub use fingerprint::sha256;
pub use message::{Message, Role};
pub use refusal::ConversationRefusal;
pub use template::ChatTemplate;
