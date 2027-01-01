//! The admitted file, and what every path reads in it: its directory, its
//! vocabulary and the length that it declares. The reader is lent what the
//! file asks for, so no valid file passes a capacity written here.
use super::file::{Admitted, Arrival, File, DENSE, PIECE};
use super::{row, Failure};
use tacosgpu_core::{Gguf, GgufLimits, ModelConfiguration, Tokenizer};

/// The whole file, in the memory of the module: the processor computes from it. It is immutable
/// once it was admitted. A request borrows the rows of the context of its module, and reads
/// nothing that an earlier one left there.
pub struct Bonsai(Vec<u8>);

impl Bonsai {
    /// Read the published 1.7B file, and no other.
    pub fn open(file: &dyn File) -> Result<Self, Failure> {
        Self::admitted(file, &[DENSE])
    }

    /// Read a file of `list`. Each piece goes to its place as it comes, and its SHA-256 is counted
    /// on the way: there is no model before the last byte was checked.
    pub fn admitted(file: &dyn File, list: &[Admitted]) -> Result<Self, Failure> {
        let mut arrival = Arrival::new(file, list)?;
        let size = usize::try_from(arrival.left()).map_err(|_| Failure::InsufficientMemory)?;
        let (mut bytes, mut came) = (row(size)?, 0);
        while came < size {
            let end = size.min(came + PIECE);
            came += arrival.read(&mut bytes[came..end])?.len();
        }
        arrival.check()?;
        Ok(Self(bytes))
    }

    /// Give `run` the directory of the file, indexed in as many places as it asks for.
    fn directory<T>(
        &self,
        run: impl FnOnce(&Gguf<'_, '_>) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let (limits, bad) = (GgufLimits::default(), Failure::InvalidModel);
        let mut index = row(Gguf::places(&self.0, &limits).map_err(|_| bad)?)?;
        run(&Gguf::parse(&self.0, &limits, &mut index).map_err(|_| bad)?)
    }

    /// The same, with the vocabulary of the file.
    pub(super) fn read<T>(
        &self,
        run: impl FnOnce(&Gguf<'_, '_>, &Tokenizer<'_, '_>) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        self.directory(|gguf| {
            let bad = Failure::InvalidModel;
            let rows = Tokenizer::rows(gguf).map_err(|_| bad)?;
            let mut index = row(rows.index)?;
            let tokenizer =
                Tokenizer::read(gguf, &mut index, &mut row(rows.building)?).map_err(|_| bad)?;
            run(gguf, &tokenizer)
        })
    }

    pub(super) fn configuration(&self) -> Result<ModelConfiguration, Failure> {
        self.directory(|gguf| ModelConfiguration::read(gguf).map_err(|_| Failure::InvalidModel))
    }

    /// The longest context that the file declares: the high bound of the
    /// setting, and the context of a module that is given none.
    pub fn declared_context(&self) -> Result<usize, Failure> {
        Ok(self.configuration()?.shape().trained_context)
    }
}
