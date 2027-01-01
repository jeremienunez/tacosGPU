//! What a module does for its page, whatever computes. The page gives the settings of a model,
//! then its file, then one request after the other. A module serves one model, once.
use super::account::Account;
use super::file::File;
use super::prompt::Input;
use super::{Refusal, Stop};
use tacosgpu_core::ReplyPiece;

/// What the page hears while an answer is made. It keeps nothing of what it is lent.
pub trait Listener {
    /// The prompt is taken, and has this many tokens: its computation starts.
    fn prefill(&self, tokens: usize);

    /// The next token, with the whole characters that it ends, said to be thinking or answer. At
    /// the end of the text, no token and what was left of a character.
    fn fragment(&self, token: Option<u32>, piece: ReplyPiece<'_>);

    /// Whether the page wants no more of it.
    fn cancelled(&self) -> bool;
}

/// One request of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asked<'r> {
    /// How its bytes are read.
    pub input: Input,
    pub bytes: &'r [u8],
    /// The most tokens to give. Without it, the text goes to its end or to the one of the
    /// context. One that passes the room is no fault.
    pub quota: Option<u64>,
}

/// A model that a module opens and serves.
pub trait Served {
    /// Whether one of the published files that it serves has this length.
    fn takes(&self, size: u64) -> bool;

    /// Take the settings that the page gives, as lines `name=value`: its file comes next.
    fn choose(&mut self, settings: &[u8]) -> Result<(), Refusal>;

    /// Read the file, and take the memory of its context. There is no model before the last byte
    /// of the file was checked, and none that holds less than the context asked.
    fn load(&mut self, file: &dyn File) -> Result<(), Refusal>;

    /// The longest context that the file declares, once it was read.
    fn declared_context(&self) -> Option<u64>;

    /// Whether its answers may think first: the thinking can then be asked, and is told apart.
    fn thinks(&self) -> bool;

    /// The bytes that a request may have beside what the model thought in it: a longer one is
    /// refused, and could fit the context only by the white space at the ends of its texts. None
    /// before there is a model.
    fn request_bytes(&self) -> usize;

    /// The empty row that its requests are laid in, with room for the longest. It is taken with
    /// the context, before the weights are read: no request lacks it later. It is given once.
    fn row(&mut self) -> Vec<u8>;

    /// What holds for the model, to join to each result. None before there is a model.
    fn account(&self) -> Option<&Account>;

    /// Answer one request. Nothing of the one before is read.
    fn answer(&mut self, asked: &Asked<'_>, page: &dyn Listener) -> Result<Stop, Refusal>;
}
