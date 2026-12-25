//! The rows of the embedding table that a list of tokens names.
use crate::{Error, Q1Matrix};

/// Write into `output` the rows of `table` that `tokens` name, one after the
/// other: the state that the first block of the model starts from. The
/// reference runtime applies no scale to them for this family of models.
///
/// Refused before anything is written: no token, or an output that is not
/// `tokens.len()` rows long (`InvalidLength`); a token that is not a row of
/// the table (`RowOutOfRange`).
pub fn embedding_f32(
    table: &Q1Matrix<'_>,
    tokens: &[u32],
    output: &mut [f32],
) -> Result<(), Error> {
    let cols = table.cols();
    if tokens.is_empty() || tokens.len().checked_mul(cols) != Some(output.len()) {
        return Err(Error::InvalidLength);
    }
    if tokens.iter().any(|&token| token as usize >= table.rows()) {
        return Err(Error::RowOutOfRange);
    }
    for (&token, row) in tokens.iter().zip(output.chunks_exact_mut(cols)) {
        table.decode_row(token as usize, row)?;
    }
    Ok(())
}
