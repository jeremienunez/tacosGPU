//! Read an admitted hybrid file: its directory alone, before the plan, or the
//! whole file. The directory has the length that the list of the admitted
//! files gives it: it is read in one piece, to its last byte, and no byte of
//! a tensor is read with it. The index of the reader has the length that the
//! reader asks for: no file is refused for an index cut too short.
use super::super::model::with_tokenizer;
use crate::{input::bounded, row, Admitted, Model, Result};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use tacosgpu_core::{Gguf, GgufLimits};

/// What a file of the right length says when its bytes are not those of its list.
const NOT_THE_FILE: &str = "model does not match the SHA-256 of its admitted file";
const SHORT: &str = "invalid GGUF directory";
/// What a directory says when its first tensor is not where its list puts it.
const ELSEWHERE: &str = "the directory of the model does not end where its admitted file says";

/// How many places the reader asks for, to index the directory that starts
/// these bytes. The header is enough: the first bytes of a file say it.
pub fn index_len(start: &[u8]) -> Result<usize> {
    Gguf::places(start, &GgufLimits::default()).map_err(|_| SHORT)
}

/// Open the file at `path` if its length is the one of `entry`.
pub(crate) fn open(path: &Path, entry: &Admitted) -> Result<File> {
    let file = File::open(path).map_err(|_| "cannot open model")?;
    let size = file.metadata().map_err(|_| "cannot inspect model")?.len();
    if size != entry.size {
        return Err("model changed while it was read");
    }
    Ok(file)
}

/// The directory of an admitted file, read from the start of `file`: every
/// byte before its first tensor, and none after. One read asks for them all:
/// a file that gives fewer is refused, and nothing is asked again.
pub fn read_directory(mut file: impl Read, entry: &Admitted) -> Result<Vec<u8>> {
    let length = usize::try_from(entry.directory).map_err(|_| "model too large")?;
    let mut bytes = row(length)?;
    file.read_exact(&mut bytes).map_err(|_| "cannot read model")?;
    Ok(bytes)
}

/// Give `run` the directory of the file, read without its tensors, and how
/// many places its index takes. A directory that stops before the length of
/// its list, or goes on after it, is refused.
pub(crate) fn with_directory<T>(
    path: &Path,
    entry: &Admitted,
    run: impl FnOnce(&Model<'_, '_>, usize) -> Result<T>,
) -> Result<T> {
    let bytes = read_directory(open(path, entry)?, entry)?;
    let places = index_len(&bytes)?;
    let mut index = row(places)?;
    let gguf =
        Gguf::parse_directory(&bytes, &GgufLimits::default(), &mut index).map_err(|_| SHORT)?;
    if gguf.data_offset() != bytes.len() as u64 {
        return Err(ELSEWHERE);
    }
    // No context is asked of a directory: the settings are not read yet.
    with_tokenizer(gguf, 0, |model| run(model, places))
}

/// Every byte of the file, held to the SHA-256 of `entry`.
pub(crate) fn proven(path: &Path, entry: &Admitted) -> Result<Vec<u8>> {
    let size = usize::try_from(entry.size).map_err(|_| "model too large")?;
    let bytes = bounded(open(path, entry)?, size, row)?;
    match entry.holds(&bytes) {
        true => Ok(bytes),
        false => Err(NOT_THE_FILE),
    }
}

/// Give `run` the whole file, once it is proven.
pub(crate) fn with_file<T>(
    path: &Path,
    entry: &Admitted,
    context: usize,
    run: impl FnOnce(&Model<'_, '_>) -> Result<T>,
) -> Result<T> {
    let bytes = proven(path, entry)?;
    let mut index = row(index_len(&bytes)?)?;
    let gguf =
        Gguf::parse(&bytes, &GgufLimits::default(), &mut index).map_err(|_| "invalid GGUF")?;
    with_tokenizer(gguf, context, run)
}
