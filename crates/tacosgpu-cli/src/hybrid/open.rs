//! Read an admitted hybrid file: its directory alone, before the plan, or the
//! whole file. The index of the reader has the length that the reader asks
//! for: no file is refused for an index cut too short.
use super::super::model::with_tokenizer;
use crate::{input::bounded, row, Admitted, Model, Result};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use tacosgpu_core::{Gguf, GgufError, GgufLimits};

/// What a file of the right length says when its bytes are not those of its list.
const NOT_THE_FILE: &str = "model does not match the SHA-256 of its admitted file";
/// The bytes read first when a directory is looked for; doubled until they
/// hold it whole.
const FIRST_READ: u64 = 1 << 24;
const SHORT: &str = "invalid GGUF directory";

/// How many places the reader asks for, to index the directory that starts
/// these bytes. The header is enough: the first bytes of a file say it.
pub fn index_len(start: &[u8]) -> Result<usize> {
    match Gguf::parse_directory(start, &GgufLimits::default(), &mut []) {
        Err(GgufError::IndexTooSmall { required }) => Ok(required),
        Ok(_) => Ok(0),
        Err(_) => Err(SHORT),
    }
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

/// Give `run` the directory of the file, read without its tensors, and how
/// many places its index takes.
pub(crate) fn with_directory<T>(
    path: &Path,
    entry: &Admitted,
    run: impl FnOnce(&Model<'_, '_>, usize) -> Result<T>,
) -> Result<T> {
    let mut file = open(path, entry)?;
    let (mut bytes, mut wanted) = (Vec::new(), FIRST_READ);
    let (mut index, mut places) = (Vec::new(), 0);
    loop {
        let more = wanted.min(entry.size).saturating_sub(bytes.len() as u64);
        let more = usize::try_from(more).map_err(|_| "model too large")?;
        bytes.try_reserve_exact(more).map_err(|_| "cannot allocate working memory")?;
        (&mut file).take(more as u64).read_to_end(&mut bytes).map_err(|_| "cannot read model")?;
        match Gguf::parse_directory(&bytes, &GgufLimits::default(), &mut index) {
            // No context is asked of a directory: the settings are not read yet.
            Ok(gguf) => return with_tokenizer(gguf, 0, |model| run(model, places)),
            Err(GgufError::IndexTooSmall { required }) => {
                index = row(required)?;
                places = required;
            }
            Err(GgufError::Truncated) if (bytes.len() as u64) < entry.size => {
                wanted = wanted.saturating_mul(2);
            }
            Err(_) => return Err(SHORT),
        }
    }
}

/// Give `run` the whole file, held to the SHA-256 of `entry`.
pub(crate) fn with_file<T>(
    path: &Path,
    entry: &Admitted,
    context: usize,
    run: impl FnOnce(&Model<'_, '_>) -> Result<T>,
) -> Result<T> {
    let size = usize::try_from(entry.size).map_err(|_| "model too large")?;
    let bytes = bounded(open(path, entry)?, size)?;
    if !entry.holds(&bytes) {
        return Err(NOT_THE_FILE);
    }
    let mut index = row(index_len(&bytes)?)?;
    let gguf =
        Gguf::parse(&bytes, &GgufLimits::default(), &mut index).map_err(|_| "invalid GGUF")?;
    with_tokenizer(gguf, context, run)
}
