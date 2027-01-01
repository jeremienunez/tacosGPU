//! The context of a module, and what answers in it. What the whole of it takes is counted from the
//! file, and no smaller context stands in. A text takes its places as it goes on.
use super::Session;
use crate::answer::{Desk, Room};
use crate::served::{Asked, Listener};
use crate::{Bonsai, Failure, Refusal, Stop};
use tacosgpu_core::{ModelRefusal, SessionLayout};

/// Where the requests of a page are read and answered, and the session that computes them, for
/// one context of one file. They serve every request.
pub struct Rows {
    desk: Desk,
    session: Session,
}

impl Rows {
    /// The context that these rows were taken for.
    pub fn context(&self) -> usize {
        self.desk.context()
    }

    /// Bytes that one request may send: no text that fits the context is longer, and no count of
    /// bytes is written.
    pub fn request_bytes(&self) -> usize {
        self.desk.request_bytes()
    }

    /// The row that the requests are laid in. It is given once.
    pub fn row(&mut self) -> Vec<u8> {
        self.desk.row()
    }

    /// Answer one request: this context bounds the prompt and what is added to it, and nothing
    /// else does. A token is given once the cache has it.
    pub fn answer(&mut self, asked: &Asked<'_>, page: &dyn Listener) -> Result<Stop, Refusal> {
        self.desk.lead(&mut self.session, asked, page)
    }
}

/// A context outside the file is a fault of the setting. A count that no row
/// can hold on this machine is a lack of memory.
pub(super) fn refusal(reason: ModelRefusal) -> Failure {
    match reason {
        ModelRefusal::ContextOutOfRange { .. } => Failure::InvalidContext,
        ModelRefusal::SizeOverflow => Failure::InsufficientMemory,
        _ => Failure::InvalidModel,
    }
}

impl Bonsai {
    /// Count the rows of `context` in the file: those of its session, and the bytes of all.
    fn room(&self, context: usize) -> Result<(SessionLayout, usize), Failure> {
        let layout = SessionLayout::new(&self.configuration, context).map_err(refusal)?;
        let desk = Room::of(self.book, context).ok_or(Failure::InsufficientMemory)?;
        let bytes = layout.bytes().checked_add(desk.bytes).ok_or(Failure::InsufficientMemory)?;
        Ok((layout, bytes))
    }

    /// Bytes of the rows of `context` once a text fills it: its tokens, the row of its session,
    /// the longest token of the file with its text, and the longest request.
    pub fn context_bytes(&self, context: usize) -> Result<usize, Failure> {
        Ok(self.room(context)?.1)
    }

    /// Serve texts of up to `context` tokens, from 1 to the length that the file declares.
    /// `budget`, when given, is what the whole context may take: one byte short refuses it now.
    /// Without one the machine alone answers, once a text needs more than it has.
    pub fn rows(&self, context: usize, budget: Option<usize>) -> Result<Rows, Failure> {
        let whole = self.context_bytes(context);
        match budget {
            Some(budget) if whole? > budget => return Err(Failure::InsufficientMemory),
            // The whole context passes what this machine counts, and a shorter text does not.
            None if whole == Err(Failure::InsufficientMemory) => {}
            _ => drop(whole?),
        }
        let desk = Desk::of(self.book, context, self.book.stops()?)?;
        Ok(Rows { desk, session: Session::new(self.book, context)? })
    }
}
