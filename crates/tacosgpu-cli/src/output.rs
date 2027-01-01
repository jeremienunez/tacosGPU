//! One step at a time, retaining only an unfinished character across tokens.
use crate::{row, Result};
use std::io::Write;
use tacosgpu_core::{Error, GenerationStep, TextOut, TokenizerRefusal};

/// Bytes that a stream of text takes for a token of `longest` bytes: the token,
/// and the text that it gives.
pub(crate) fn stream_len(longest: usize) -> Option<usize> {
    TextOut::row_len(longest)?.checked_add(longest)
}

fn send(out: &mut impl Write, fragment: &str) -> Result<()> {
    if !fragment.is_empty() {
        out.write_all(fragment.as_bytes()).map_err(|_| "cannot write stdout")?;
        out.flush().map_err(|_| "cannot flush stdout")?;
    }
    Ok(())
}

/// Write the text of the tokens that `next` gives, until it gives none: its last character is
/// then written as it is. Flush before requesting the next token, even when stdout is a pipe.
pub(crate) fn text_of(
    longest: usize,
    trace: bool,
    out: &mut impl Write,
    log: &mut impl Write,
    mut next: impl FnMut() -> Result<Option<u32>>,
    mut decode: impl FnMut(u32, &mut [u8]) -> std::result::Result<usize, TokenizerRefusal>,
) -> Result<()> {
    let mut bytes = row(longest)?;
    let mut whole = row(TextOut::row_len(longest).ok_or("token too large")?)?;
    let mut text = TextOut::new();
    while let Some(token) = next()? {
        let count = decode(token, &mut bytes).map_err(|_| "cannot decode token")?;
        let piece = bytes.get(..count).ok_or("invalid token length")?;
        let fragment = text.push(piece, &mut whole).map_err(|_| "cannot decode text")?;
        send(out, fragment)?;
        if trace {
            writeln!(log, "token {token}").map_err(|_| "cannot trace token")?;
        }
    }
    send(out, text.end())
}

/// The same for the steps of a session, then why it stopped.
/// A caller can supply a simulated step and a failing writer in tests.
pub fn stream(
    longest: usize,
    trace: bool,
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
    text_of(longest, trace, &mut out, &mut log, next, decode)?;
    writeln!(log, "stop {stop:?}").map_err(|_| "cannot report stop reason")
}
