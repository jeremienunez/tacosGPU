//! The rows of the context of a module. What they take is counted from the
//! file before any is taken, and no smaller context stands in.
use super::prompt::HEADER;
use super::{row, Bonsai, Failure};
use tacosgpu_core::{ModelRefusal, SessionLayout, TextOut};

/// The tokens of a request, the F32 row of its session, and the rows that a
/// token is written in, for one context of one file. A module takes them
/// once; every request of the module borrows them.
pub struct Rows {
    pub(super) ids: Vec<u32>,
    pub(super) arena: Vec<f32>,
    pub(super) layout: SessionLayout,
    pub(super) token: Vec<u8>,
    pub(super) text: Vec<u8>,
    pub(super) request: usize,
}

/// The lengths of these rows, and the bytes that they take together.
struct Room {
    layout: SessionLayout,
    token: usize,
    text: usize,
    request: usize,
    bytes: usize,
}

impl Rows {
    /// The context that these rows were taken for.
    pub fn context(&self) -> usize {
        self.ids.len()
    }

    /// Bytes that one request may send: for each token of the context, the
    /// longest token of the vocabulary and the header of a record. No text
    /// that fits the context is longer, and no count of bytes is written.
    pub fn request_bytes(&self) -> usize {
        self.request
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
    /// Count the rows of `context` in the file. The longest token is the one
    /// of its vocabulary, and a text may replace each byte of it.
    fn room(&self, context: usize) -> Result<Room, Failure> {
        let layout = SessionLayout::new(&self.configuration()?, context).map_err(refusal)?;
        let token = self.read(|_, tokenizer| Ok(tokenizer.longest_token()))?;
        let count = || {
            let text = TextOut::row_len(token)?;
            let ids = context.checked_mul(size_of::<u32>())?;
            let bytes = layout.bytes().checked_add(ids)?.checked_add(token)?.checked_add(text)?;
            let request = token.checked_add(HEADER)?.checked_mul(context)?;
            Some(Room { layout, token, text, request, bytes })
        };
        count().ok_or(Failure::InsufficientMemory)
    }

    /// Bytes of the rows of `context`: its tokens, the row of its session, and
    /// the longest token of the file with its text.
    pub fn context_bytes(&self, context: usize) -> Result<usize, Failure> {
        Ok(self.room(context)?.bytes)
    }

    /// Take the rows of `context`, from 1 to the length that the file declares.
    /// `budget`, when given, is what they may take: one byte short refuses
    /// them before any is taken. Without one the allocator alone answers.
    pub fn rows(&self, context: usize, budget: Option<usize>) -> Result<Rows, Failure> {
        let Room { layout, token, text, request, bytes } = self.room(context)?;
        if budget.is_some_and(|budget| bytes > budget) {
            return Err(Failure::InsufficientMemory);
        }
        Ok(Rows {
            ids: row(context)?,
            arena: row(layout.values())?,
            token: row(token)?,
            text: row(text)?,
            layout,
            request,
        })
    }
}
