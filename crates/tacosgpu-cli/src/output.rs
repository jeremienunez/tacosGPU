//! One step at a time, retaining only an unfinished character across tokens.
use crate::{row, Result};
use std::fmt::Arguments;
use std::io::Write;
use tacosgpu_core::TokenizerRefusal;
use tacosgpu_core::{Error, GenerationStep, ReplyOut, ReplyPart, ReplyPiece, TextOut};

/// Bytes that a stream of text takes for a token of `longest` bytes: the token,
/// and the text that it gives.
pub(crate) fn stream_len(longest: usize) -> Option<usize> {
    TextOut::row_len(longest)?.checked_add(longest)
}

/// Where a reply is written: the answer to `out`, and to `log` what the model thought before it,
/// among the lines that the command says of itself.
struct Written<'w, O, L> {
    out: &'w mut O,
    log: &'w mut L,
    /// Whether the thinking stopped inside a line.
    open: bool,
}

impl<O: Write, L: Write> Written<'_, O, L> {
    /// Write a piece where its part goes, and flush it: a pipe has it before the next token.
    fn piece(&mut self, ReplyPiece { part, text }: ReplyPiece<'_>) -> Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        if part == ReplyPart::Thinking {
            self.open = !text.ends_with('\n');
            self.log.write_all(text.as_bytes()).map_err(|_| "cannot write thinking")?;
            return self.log.flush().map_err(|_| "cannot write thinking");
        }
        self.end_line()?;
        self.out.write_all(text.as_bytes()).map_err(|_| "cannot write stdout")?;
        self.out.flush().map_err(|_| "cannot flush stdout")
    }

    /// Have what follows start a line: the thinking may have stopped inside one.
    fn end_line(&mut self) -> Result<()> {
        match std::mem::take(&mut self.open) {
            true => self.log.write_all(b"\n").map_err(|_| "cannot write thinking"),
            false => Ok(()),
        }
    }

    fn line(&mut self, line: Arguments<'_>) -> Result<()> {
        self.end_line()?;
        writeln!(self.log, "{line}").map_err(|_| "cannot trace token")
    }
}

/// Write the text of the tokens that `next` gives, until it gives none: its last character is
/// then written as it is. `reply` says what is thinking and what is answer; with `trace` each
/// token is named. What `log` receives next starts a line.
pub(crate) fn text_of(
    longest: usize,
    (trace, mut reply): (bool, ReplyOut),
    out: &mut impl Write,
    log: &mut impl Write,
    mut next: impl FnMut() -> Result<Option<u32>>,
    mut decode: impl FnMut(u32, &mut [u8]) -> std::result::Result<usize, TokenizerRefusal>,
) -> Result<()> {
    let mut bytes = row(longest)?;
    let mut whole = row(TextOut::row_len(longest).ok_or("token too large")?)?;
    let mut written = Written { out, log, open: false };
    while let Some(token) = next()? {
        let count = decode(token, &mut bytes).map_err(|_| "cannot decode token")?;
        let held = bytes.get(..count).ok_or("invalid token length")?;
        let piece = reply.push(token, held, &mut whole).map_err(|_| "cannot decode text")?;
        written.piece(piece)?;
        if trace {
            written.line(format_args!("token {token}"))?;
        }
    }
    written.piece(reply.end())?;
    written.end_line()
}

/// The same for the steps of a session, then why it stopped.
/// A caller can supply a simulated step and a failing writer in tests.
pub fn stream(
    longest: usize,
    trace: bool,
    reply: ReplyOut,
    mut out: impl Write,
    mut log: impl Write,
    mut step: impl FnMut() -> std::result::Result<GenerationStep, Error>,
    decode: impl FnMut(u32, &mut [u8]) -> std::result::Result<usize, TokenizerRefusal>,
) -> Result<()> {
    let mut stop = GenerationStep::Limit;
    let next = || {
        stop = step().map_err(|_| "generation failed")?;
        Ok(match stop {
            GenerationStep::Token(id) => Some(id),
            _ => None,
        })
    };
    text_of(longest, (trace, reply), &mut out, &mut log, next, decode)?;
    writeln!(log, "stop {stop:?}").map_err(|_| "cannot report stop reason")
}
