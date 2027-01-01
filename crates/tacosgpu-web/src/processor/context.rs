//! The rows of the context of a module. What they take is counted from the
//! file before any is taken, and no smaller context stands in.
use super::Session;
use crate::answer::{Desk, Room};
use crate::served::{Asked, Listener};
use crate::{Bonsai, Failure, Refusal, Stop};
use tacosgpu_core::{ModelRefusal, SessionLayout};

/// Where the requests of a page are read and answered, and the session that computes them, for
/// one context of one file. A module takes these rows once, for every request.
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
fn refusal(reason: ModelRefusal) -> Failure {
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

    /// Bytes of the rows of `context`: its tokens, the row of its session, the longest token of
    /// the file with its text, and the longest request.
    pub fn context_bytes(&self, context: usize) -> Result<usize, Failure> {
        Ok(self.room(context)?.1)
    }

    /// Take the rows of `context`, from 1 to the length that the file declares.
    /// `budget`, when given, is what they may take: one byte short refuses
    /// them before any is taken. Without one the allocator alone answers.
    pub fn rows(&self, context: usize, budget: Option<usize>) -> Result<Rows, Failure> {
        let (layout, bytes) = self.room(context)?;
        if budget.is_some_and(|budget| bytes > budget) {
            return Err(Failure::InsufficientMemory);
        }
        let desk = Desk::of(self.book, context, self.book.stops()?)?;
        Ok(Rows { desk, session: Session::new(self.book, layout)? })
    }
}
