//! The directory of a model file: what its start says of the whole, without its weights. Every
//! position that it gives is exact, or the file is refused before any weight is read.
use super::{Arrival, PIECE};
use crate::{row, Failure};
use tacosgpu_core::{Gguf, GgufLimits, Tokenizer};

/// The start of a file: its whole directory, and the first bytes of its weights that came with it.
pub struct Start(Vec<u8>);

impl Start {
    /// Read a file from its first byte on, until its directory is whole.
    pub fn read(arrival: &mut Arrival<'_>) -> Result<Self, Failure> {
        let mut bytes = Vec::new();
        loop {
            // As much again each time: a long directory is walked a few times, not at each piece.
            let more = usize::try_from(arrival.left()).unwrap_or(usize::MAX);
            let whole = bytes.len() + more.min(PIECE.max(bytes.len()));
            let came = bytes.len();
            bytes.try_reserve_exact(whole - came).map_err(|_| Failure::InsufficientMemory)?;
            bytes.resize(whole, 0);
            arrival.fill(&mut bytes[came..])?;
            match Directory::of(&bytes).with(|_| Ok(())) {
                Err(Failure::ModelCut) if arrival.left() > 0 => {}
                read => return read.map(|()| Self(bytes)),
            }
        }
    }

    /// What came of the file.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    /// What it says of the whole.
    pub fn directory(&self) -> Directory<'_> {
        Directory::of(&self.0)
    }
}

/// What the first bytes of a file say. The reader is lent what the file asks for, so no valid
/// file passes a capacity written here.
#[derive(Clone, Copy)]
pub struct Directory<'b>(&'b [u8]);

impl<'b> Directory<'b> {
    /// The directory that starts these bytes, whatever follows it.
    pub const fn of(bytes: &'b [u8]) -> Self {
        Self(bytes)
    }

    /// Give `run` the directory, indexed in as many places as it asks for.
    pub fn with<T, E: From<Failure>>(
        self,
        run: impl FnOnce(&Gguf<'b, '_>) -> Result<T, E>,
    ) -> Result<T, E> {
        let limits = GgufLimits::default();
        let mut index = row(Gguf::places(self.0, &limits).map_err(Failure::from)?)?;
        run(&Gguf::parse_directory(self.0, &limits, &mut index).map_err(Failure::from)?)
    }

    /// The same, with the vocabulary of the file.
    pub fn with_vocabulary<T, E: From<Failure>>(
        self,
        run: impl FnOnce(&Gguf<'b, '_>, &Tokenizer<'_, '_>) -> Result<T, E>,
    ) -> Result<T, E> {
        self.with(|gguf| {
            let bad = Failure::InvalidModel;
            let rows = Tokenizer::rows(gguf).map_err(|_| bad)?;
            let mut index = row(rows.index)?;
            let mut building = row(rows.building)?;
            let read = Tokenizer::read(gguf, &mut index, &mut building);
            run(gguf, &read.map_err(|_| bad)?)
        })
    }
}
