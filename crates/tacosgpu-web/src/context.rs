//! The rows of the context that a module is created with. What they take is
//! counted from the file before any is taken, and no smaller context stands in.
use super::prompt::HEADER;
use super::{row, Bonsai, Failure, PLACES};
use tacosgpu_core::{Gguf, GgufLimits, ModelConfiguration, ModelRefusal, SessionLayout, Tokenizer};

/// The tokens of a request and the F32 row of its session, for one context.
/// A module takes them once; every request of the module borrows them.
pub struct Rows {
    pub(super) ids: Vec<u32>,
    pub(super) arena: Vec<f32>,
    pub(super) layout: SessionLayout,
    pub(super) request: usize,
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
    fn configuration(&self) -> Result<ModelConfiguration, Failure> {
        let mut places = [0; PLACES];
        let gguf = Gguf::parse(&self.0, &GgufLimits::default(), &mut places)
            .map_err(|_| Failure::InvalidModel)?;
        ModelConfiguration::read(&gguf).map_err(|_| Failure::InvalidModel)
    }

    /// Bytes of the longest token of the vocabulary, read in the file.
    fn longest_token(&self) -> Result<usize, Failure> {
        let bad = Failure::InvalidModel;
        let mut places = [0; PLACES];
        let gguf = Gguf::parse(&self.0, &GgufLimits::default(), &mut places).map_err(|_| bad)?;
        let sizes = Tokenizer::rows(&gguf).map_err(|_| bad)?;
        let mut index = row(sizes.index)?;
        let tokenizer =
            Tokenizer::read(&gguf, &mut index, &mut row(sizes.building)?).map_err(|_| bad)?;
        let count = u32::try_from(tokenizer.token_count()).map_err(|_| bad)?;
        (0..count).try_fold(0, |longest: usize, id| {
            Ok(longest.max(tokenizer.token_bytes(id, &mut []).map_err(|_| bad)?))
        })
    }

    /// The longest context that the file declares: the high bound of the setting.
    pub fn declared_context(&self) -> Result<usize, Failure> {
        Ok(self.configuration()?.shape().trained_context)
    }

    fn layout(&self, context: usize) -> Result<(SessionLayout, usize), Failure> {
        let layout = SessionLayout::new(&self.configuration()?, context).map_err(refusal)?;
        let bytes = context
            .checked_mul(size_of::<u32>())
            .and_then(|ids| ids.checked_add(layout.bytes()))
            .ok_or(Failure::InsufficientMemory)?;
        Ok((layout, bytes))
    }

    /// Bytes of the rows of `context`: its tokens and the row of its session.
    pub fn context_bytes(&self, context: usize) -> Result<usize, Failure> {
        Ok(self.layout(context)?.1)
    }

    /// Take the rows of `context`, from 1 to the length that the file declares.
    /// `budget`, when given, is what they may take: one byte short refuses
    /// them before any is taken. Without one the allocator alone answers.
    pub fn rows(&self, context: usize, budget: Option<usize>) -> Result<Rows, Failure> {
        let (layout, bytes) = self.layout(context)?;
        if budget.is_some_and(|budget| bytes > budget) {
            return Err(Failure::InsufficientMemory);
        }
        let request = self
            .longest_token()?
            .checked_add(HEADER)
            .and_then(|each| each.checked_mul(context))
            .ok_or(Failure::InsufficientMemory)?;
        Ok(Rows { ids: row(context)?, arena: row(layout.values())?, layout, request })
    }
}
