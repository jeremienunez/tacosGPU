//! Where the requests of a page are answered, one after the other.
use super::generator::{Executed, Generator};
use super::Book;
use crate::prompt::{self, HEADER, ID};
use crate::served::{Asked, Listener};
use crate::settings::Settled;
use crate::{row, Failure, Refusal, Stop};
use tacosgpu_core::{GenerationStep, GreedyRequest, TextOut};
use tacosgpu_gpu::{Executor, Trouble};

/// The lengths of the rows of a desk, for one context of one vocabulary.
pub struct Room {
    token: usize,
    text: usize,
    /// The bytes that a request may have: for each token of the context, the longest of the
    /// vocabulary and the header of a record, or the digits of a number. A longer request fits
    /// the context only by what its template leaves out: a past thinking, which is not counted
    /// here, and the white space at the two ends of a text, which is. A request that is longer by
    /// that white space alone is refused. No count of bytes is written.
    request: usize,
    /// What the rows take together.
    pub bytes: usize,
}

impl Room {
    /// None if this machine cannot count them.
    pub fn of(book: &Book, context: usize) -> Option<Self> {
        // The longest token is one of the vocabulary, and a text may replace each byte of it.
        let token = book.tokenizer.longest_token();
        let text = TextOut::row_len(token)?;
        let ids = context.checked_mul(size_of::<u32>())?;
        let request = token.checked_add(HEADER)?.max(ID).checked_mul(context)?;
        let bytes = ids.checked_add(token)?.checked_add(text)?.checked_add(request)?;
        Some(Self { token, text, request, bytes })
    }
}

/// The rows that every answer of a model is made in, with its vocabulary. A request reads nothing
/// of the one before.
pub struct Desk {
    book: &'static Book,
    /// The tokens that end a text.
    stops: Vec<u32>,
    /// The tokens of a prompt: as many places as the context has.
    ids: Vec<u32>,
    /// The bytes of a token, then the text that it gives.
    token: Vec<u8>,
    text: Vec<u8>,
    request: usize,
    /// Where the longest request is laid, until the page takes it.
    row: Vec<u8>,
}

impl Desk {
    /// Take the rows of the context that holds for the model of `book`.
    pub fn open(book: &'static Book, settled: &Settled) -> Result<Self, Refusal> {
        let stops = if settled.ignores_end() { Vec::new() } else { book.stops()? };
        // A context past what this machine counts has no row either.
        let context = usize::try_from(settled.context()).unwrap_or(usize::MAX);
        Self::of(book, context, stops).map_err(|code| Refusal::about("context", code))
    }

    /// Take the rows of `context` tokens. `stops` end a text.
    pub(crate) fn of(
        book: &'static Book,
        context: usize,
        stops: Vec<u32>,
    ) -> Result<Self, Failure> {
        let room = Room::of(book, context).ok_or(Failure::InsufficientMemory)?;
        let Room { token, text, request, .. } = room;
        let (ids, token, text) = (row(context)?, row(token)?, row(text)?);
        let mut row = Vec::new();
        row.try_reserve_exact(request).map_err(|_| Failure::InsufficientMemory)?;
        Ok(Self { book, stops, ids, token, text, request, row })
    }

    /// The tokens that the prompt and its answer may have together.
    pub fn context(&self) -> usize {
        self.ids.len()
    }

    /// The bytes that a request may have.
    pub fn request_bytes(&self) -> usize {
        self.request
    }

    /// The empty row that the requests are laid in, with room for the longest. It is given once.
    pub fn row(&mut self) -> Vec<u8> {
        core::mem::take(&mut self.row)
    }

    /// Have `executor` answer one request, and give its text to the page as it comes. Refused
    /// before the executor receives anything: a request that cannot be read, or that the context
    /// cannot hold. After a trouble nothing more is given.
    pub fn answer(
        &mut self,
        executor: &mut dyn Executor,
        asked: &Asked<'_>,
        page: &dyn Listener,
    ) -> Result<Stop, Refusal> {
        self.lead(&mut Executed(executor), asked, page)
    }

    /// The same, whatever gives the tokens. The quota stops them first, then the end of the
    /// text, then the one of the context. A card that is full once the text started ends it too:
    /// one that has no room for the prompt refuses it.
    pub(crate) fn lead(
        &mut self,
        generator: &mut dyn Generator,
        asked: &Asked<'_>,
        page: &dyn Listener,
    ) -> Result<Stop, Refusal> {
        let Self { book, stops, ids, token, text, request, .. } = self;
        let given = (asked.bytes, asked.input);
        prompt::check_bytes(given, *request, ids.len())?;
        // A quota past what this machine counts is past any context too.
        let quota = asked.quota.unwrap_or(u64::MAX);
        let limit = usize::try_from(quota).unwrap_or(usize::MAX);
        let count = prompt::encode(book.template, &book.tokenizer, given, limit, ids)?;
        let mut output = prompt::reply(book.template, &book.tokenizer, asked.input)?;
        page.prefill(count);
        let cancelled = || page.cancelled();
        let asked = GreedyRequest { prompt: &ids[..count], stops, limit };
        let mut next = generator.begin(&asked, &cancelled)?;
        let stop = loop {
            let id = match next() {
                Ok(GenerationStep::Token(id)) => id,
                Ok(GenerationStep::Limit) => break Stop::Limit,
                Ok(GenerationStep::Eos) => break Stop::Eos,
                Ok(GenerationStep::ContextFull) => break Stop::Context,
                Err(Trouble::Memory { .. }) => break Stop::Memory,
                Err(trouble) => return Err(trouble.into()),
            };
            let bytes = book.tokenizer.token_bytes(id, token).map_err(|_| Failure::InvalidModel)?;
            let whole = output.push(id, &token[..bytes], text);
            page.fragment(Some(id), whole.map_err(|_| Failure::GenerationFailed)?);
        };
        page.fragment(None, output.end());
        Ok(stop)
    }
}
