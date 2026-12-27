//! One step at a time, retaining only an unfinished character across tokens.
use crate::{row, Result};
use std::io::Write;
use tacosgpu_core::{Error, GenerationStep, TextOut, TokenizerRefusal};

fn send(out: &mut impl Write, fragment: &str) -> Result<()> {
    if !fragment.is_empty() {
        out.write_all(fragment.as_bytes()).map_err(|_| "cannot write stdout")?;
        out.flush().map_err(|_| "cannot flush stdout")?;
    }
    Ok(())
}

/// Flush before requesting the next token, even when stdout is a pipe.
/// A caller can supply a simulated step and a failing writer in tests.
pub fn stream(
    longest: usize,
    trace: bool,
    mut out: impl Write,
    mut log: impl Write,
    mut step: impl FnMut() -> std::result::Result<GenerationStep, Error>,
    mut decode: impl FnMut(u32, &mut [u8]) -> std::result::Result<usize, TokenizerRefusal>,
) -> Result<()> {
    // At most three pending bytes. Each input byte can produce at most
    // three UTF-8 bytes if it needs its own replacement character.
    let capacity =
        longest.checked_add(3).and_then(|n| n.checked_mul(3)).ok_or("token too large")?;
    let mut bytes = row(longest)?;
    let mut whole = row(capacity)?;
    let mut text = TextOut::new();
    loop {
        let token = match step().map_err(|_| "generation failed")? {
            GenerationStep::Token(id) => id,
            stop => {
                send(&mut out, text.end())?;
                return writeln!(log, "stop {stop:?}").map_err(|_| "cannot report stop reason");
            }
        };
        let count = decode(token, &mut bytes).map_err(|_| "cannot decode token")?;
        let piece = bytes.get(..count).ok_or("invalid token length")?;
        let fragment = text.push(piece, &mut whole).map_err(|_| "cannot decode text")?;
        send(&mut out, fragment)?;
        if trace {
            writeln!(log, "token {token}").map_err(|_| "cannot trace token")?;
        }
    }
}
