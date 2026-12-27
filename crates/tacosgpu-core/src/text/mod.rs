//! A text on its way in and on its way out.
//!
//! On the way in, a text may arrive in parts: `JoinedText` puts them
//! together in a row of bytes that the caller lends, so that the text is cut
//! into tokens once, whole. On the way out, the bytes of a token may stop
//! inside a character: `TextOut` gives whole characters only. Nothing is
//! shortened to fit a row: a row that is too short refuses, with the length
//! that it must have. The rules are in docs/TEXT.md.
//!
//! What each file of this folder holds:
//!
//! - `joined`: `JoinedText`, the parts of a text put together.
//! - `whole`: `TextOut`, the bytes of tokens given back as whole characters.
//! - `refusal`: every reason for which a row of text gives no text.
mod joined;
mod refusal;
mod whole;

pub use joined::JoinedText;
pub use refusal::TextRefusal;
pub use whole::TextOut;
