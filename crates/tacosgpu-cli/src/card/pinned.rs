//! An admitted file of either family, as a card needs it: its directory alone, which says what
//! to take, then the whole of it once it is proven.
use crate::budget::Directory;
use crate::{hybrid, model, Admitted, Model, Result};
use std::path::Path;

pub(super) enum Pinned<'f> {
    /// The 1.7B file, or one that is no admitted file: its directory is refused.
    Dense(&'f Path),
    /// A file of the list.
    Hybrid(&'f Path, &'f Admitted),
}

impl<'f> Pinned<'f> {
    /// Which file this is, by its length. Nothing is opened.
    pub(super) fn of(path: &'f Path, admitted: &'f [Admitted]) -> Self {
        match model::hybrid_entry(path, admitted) {
            Some(entry) => Self::Hybrid(path, entry),
            None => Self::Dense(path),
        }
    }

    /// Give `run` the directory, read without any tensor.
    pub(super) fn with_directory<T>(
        &self,
        run: impl FnOnce(&Model<'_, '_>) -> Result<T>,
    ) -> Result<T> {
        match self {
            Self::Dense(path) => Directory::open(path)?.with_model(run),
            Self::Hybrid(path, entry) => {
                hybrid::open::with_directory(path, entry, |model, _| run(model))
            }
        }
    }

    /// Every byte of the file, held to its SHA-256.
    pub(super) fn proven(&self) -> Result<Vec<u8>> {
        match self {
            Self::Dense(path) => model::proven(path),
            Self::Hybrid(path, entry) => hybrid::open::proven(path, entry),
        }
    }
}
