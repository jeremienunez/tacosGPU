//! The admitted file, whole in the memory of the module, and what every path reads in it: its
//! directory, its vocabulary and the length that it declares.
use super::file::{Admitted, Arrival, Directory, File, DENSE};
use super::{row, Failure};
use tacosgpu_core::{Gguf, Limits, ModelConfiguration, Tokenizer};

/// The whole file, in the memory of the module: the processor computes from it. It is immutable
/// once it was admitted. A request borrows the rows of the context of its module, and reads
/// nothing that an earlier one left there.
pub struct Bonsai {
    name: &'static str,
    bytes: Vec<u8>,
}

impl Bonsai {
    /// Read the published 1.7B file, and no other.
    pub fn open(file: &dyn File) -> Result<Self, Failure> {
        Self::admitted(file, &[DENSE])
    }

    /// Read a file of `list`. Each piece goes to its place as it comes, and its SHA-256 is counted
    /// on the way: there is no model before the last byte was checked.
    pub fn admitted(file: &dyn File, list: &[Admitted]) -> Result<Self, Failure> {
        let mut arrival = Arrival::new(file, list)?;
        let size = usize::try_from(arrival.left()).map_err(|_| Failure::ModelTooLarge)?;
        let mut bytes = row(size)?;
        arrival.fill(&mut bytes)?;
        arrival.check()?;
        Ok(Self { name: arrival.admitted().name, bytes })
    }

    /// The name under which the file is published.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// Give `run` the directory of the file and its vocabulary.
    pub(super) fn read<T>(
        &self,
        run: impl FnOnce(&Gguf<'_, '_>, &Tokenizer<'_, '_>) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        Directory::of(&self.bytes).with_vocabulary(run)
    }

    pub(super) fn configuration(&self) -> Result<ModelConfiguration, Failure> {
        Directory::of(&self.bytes)
            .with(|gguf| ModelConfiguration::read(gguf).map_err(|_| Failure::InvalidModel))
    }

    /// The longest context that the file declares: the high bound of the
    /// setting, and the context of a module that is given none.
    pub fn declared_context(&self) -> Result<usize, Failure> {
        Ok(self.configuration()?.shape().trained_context)
    }

    /// What the file and this machine allow to the settings.
    pub fn limits(&self) -> Result<Limits, Failure> {
        let configuration = self.configuration()?;
        let shape = configuration.shape();
        let (context, width) = (shape.trained_context as u64, shape.embedding as u64);
        Ok(Limits { context, width, machine: usize::MAX as u64, ..Limits::unknown() })
    }
}
